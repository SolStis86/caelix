# 04b. Entity Lifecycle and Identity State Machine

## Purpose

This document formalises the lifecycle of entities within the canonical world model. It defines the states an entity can occupy, the transitions between them, the rules governing identity evolution, and the evidence chain implications of every state change.

Document 03b defined the **track lifecycle** — how the fusion engine manages sensor-derived tracks. This document operates one level above that: it defines how the **world model** manages entities as persistent, identity-bearing abstractions that may be backed by one or more tracks over their lifetime.

The distinction matters. A track is a sensor-level hypothesis. An entity is a platform-level belief about something that exists in the world. Tracks feed entities, but the relationship is not always one-to-one.

---

## 1. Core Concepts

### 1.1 Entity vs. Track

| Concept | Scope | Lifetime | Identity |
|---|---|---|---|
| **Track** | Fusion engine | Sensor-observation-driven; may be short-lived | None inherently; purely kinematic |
| **Entity** | World model | Persists across track gaps, sensor handoffs, and reacquisitions | Carries an evolving identity belief |

A single entity may be backed by:

- One confirmed track (the normal case).
- Multiple concurrent tracks from different sensors that have been correlated.
- No current track (the entity is dormant but retained for reacquisition).
- A sequence of tracks over time, linked by reacquisition or signature matching.

### 1.2 Identity as belief

As established in document 04, identity is probabilistic. An entity's identity belief includes:

- A set of candidate labels with confidence scores.
- A best-current-label (which may be "unknown").
- Cross-modal consistency score.
- Stability window — how long the current best label has been stable.
- Evidence references supporting each candidate.

Identity beliefs are **revised**, not replaced. Every change to the identity belief is an event that is recorded, timestamped, and linked to the evidence that caused it.

---

## 2. Entity States

An entity in the world model occupies exactly one of the following states at any given time:

### 2.1 State definitions

**Candidate**
A new entity hypothesis, created when the fusion engine promotes a tentative track to confirmed status and no existing entity claims it. The entity exists but has minimal evidence. It is visible to the world model but not yet promoted to downstream consumers (risk engine, operator UI) unless configured otherwise.

**Active**
The entity has sufficient evidence to be treated as a real, present object in the monitored environment. It has at least one confirmed backing track, a kinematic state with bounded uncertainty, and may have classification and identity hypotheses. It is visible to all downstream services.

**Degraded**
The entity is still considered present, but its backing evidence has weakened. This may occur because:
- The primary backing track is coasting (no recent observations).
- Sensor coverage has dropped, reducing modality diversity.
- Identity confidence has fallen below a threshold.
- Conflicting observations have introduced ambiguity.

A degraded entity remains visible to downstream services, but its uncertainty is explicitly elevated and its risk grade confidence is penalised.

**Occluded**
The entity is expected to be temporarily unobservable. This is a context-driven state: the world model has evidence (e.g., the entity entered a known radar shadow, moved behind a structure, or entered a zone with no camera coverage) that explains the loss of observations. The entity's state is predicted forward with growing uncertainty, but with the expectation that it will reappear.

**Dormant**
The entity has not been observed for an extended period beyond what occlusion can explain. It is retained in the world model at low priority because its signature and last-known state may be useful for future reacquisition. Dormant entities are not visible to the operator UI by default but can be queried.

**Resolved**
The entity's lifecycle in the current session has ended through an understood mechanism: it left the monitored area via a known exit, it was positively identified and its departure was observed, or an operator explicitly closed it. Resolved entities are archived with their full evidence chain.

**Merged**
This entity has been absorbed into another entity. The merged entity is no longer independently active. Its evidence chain is linked to the surviving entity. The merge event records the rationale, the surviving entity ID, and the evidence that triggered the merge.

**Split**
This entity has been divided into two or more successor entities. The original entity ID is retired. Each successor inherits a portion of the evidence chain, with attribution. The split event records the rationale, successor entity IDs, and the evidence that triggered the split.

**Dropped**
The entity has been removed from the world model because it exceeded the maximum dormancy retention period without reacquisition, or because it was determined to be a false track (e.g., a persistent clutter source). Dropped entities are archived but flagged as non-retained.

### 2.2 State summary

```
Candidate → Active → Degraded → Dormant → Dropped
                  ↕         ↕
              Occluded    Resolved
              
Any active-family state → Merged
Any active-family state → Split
```

---

## 3. State Transitions

### 3.1 Transition table

| From | To | Trigger | Evidence required |
|---|---|---|---|
| Candidate | Active | Confirmation criteria met: N observations across M seconds, or multi-sensor correlation | Observation refs, correlation score |
| Candidate | Dropped | Confirmation window expired without sufficient evidence | Timeout record |
| Active | Degraded | Backing track enters coasting, or modality diversity drops below threshold, or identity confidence drops | Track state change event, sensor coverage event |
| Active | Occluded | Entity enters a known unobservable zone, or contextual model predicts temporary loss | Zone geometry evidence, occlusion model output |
| Active | Resolved | Entity observed exiting monitored area, or operator marks as resolved | Exit detection event, operator action ref |
| Active | Merged | Merge triggered (see §4) | Merge rationale bundle |
| Active | Split | Split triggered (see §5) | Split rationale bundle |
| Degraded | Active | New observations received, backing track re-confirmed, or modality diversity restored | Observation refs |
| Degraded | Dormant | Degradation duration exceeds threshold D_dormant | Timeout record |
| Degraded | Merged | Merge triggered while degraded | Merge rationale bundle |
| Degraded | Resolved | Operator resolves a degraded entity | Operator action ref |
| Occluded | Active | Observation received consistent with predicted reappearance | Observation refs, reacquisition score |
| Occluded | Degraded | Expected reappearance window exceeded without observation | Timeout record |
| Occluded | Dormant | Extended non-observation beyond occlusion model bounds | Timeout record, occlusion model output |
| Dormant | Active | Reacquisition via signature match or positional correlation | Signature match score, correlation evidence |
| Dormant | Dropped | Maximum retention period exceeded | Retention policy record |

### 3.2 Configurable parameters

All transition thresholds are configurable per entity class, per site, and per operational context:

| Parameter | Description | Example default |
|---|---|---|
| `confirm_obs_count` | Minimum observations for Candidate → Active | 3 |
| `confirm_window_s` | Time window for confirmation observations | 10s |
| `confirm_timeout_s` | Maximum time in Candidate before drop | 30s |
| `degrade_coast_s` | Track coasting duration before Active → Degraded | 15s |
| `degrade_modality_min` | Minimum modality count to remain Active | 1 |
| `degrade_identity_min` | Minimum identity confidence to remain Active | 0.2 |
| `dormant_threshold_s` | Degraded duration before Dormant | 300s |
| `occlusion_max_s` | Maximum occlusion duration before Degraded | 120s |
| `dormant_retention_s` | Maximum Dormant duration before Dropped | 3600s |
| `reacq_sig_threshold` | Minimum signature match score for Dormant → Active | 0.7 |
| `reacq_pos_threshold_m` | Maximum position deviation for positional reacquisition | 50m |

---

## 4. Entity Merge

### 4.1 When merge occurs

A merge is triggered when the world model determines that two entities likely represent the same physical object. This can happen because:

- Two tracks from different sensors are correlated for the first time (the most common case during initial acquisition).
- An entity that was split is later determined to have been a single object.
- Identity evidence (signature matching) reveals that two separately tracked entities are the same.
- An operator manually asserts a merge.

### 4.2 Merge procedure

1. **Select survivor**: the entity with the longer evidence history, higher identity confidence, or more diverse sensor backing becomes the survivor. If ambiguous, prefer the entity with the lower (earlier-created) entity ID for determinism.

2. **Transfer evidence**: all observation references, signature links, identity candidates, and risk assessment history from the absorbed entity are linked to the survivor. They are not copied — they are re-referenced to preserve immutability.

3. **Reconcile identity**: the survivor's identity belief is updated by incorporating the absorbed entity's identity candidates. If the absorbed entity had a higher-confidence identity, this may change the survivor's best label.

4. **Reconcile state**: the survivor's kinematic state is updated using a covariance-weighted merge of the two state estimates at the time of merge.

5. **Record merge event**: a `MergeEvent` is written to the evidence store containing:
   - survivor entity ID
   - absorbed entity ID
   - merge rationale (kinematic overlap, signature match, operator action, etc.)
   - evidence references that triggered the merge
   - identity state before and after
   - timestamp
   - policy version

6. **Notify downstream**: the world model emits a `WorldEvent::EntityMerged` event so the risk engine, operator UI, and evidence store can update accordingly.

### 4.3 Merge of two confirmed, high-confidence entities

This is the hardest case. Both entities have accumulated substantial, independent evidence chains. The merge procedure above still applies, but with additional safeguards:

- The merge must be logged with elevated audit priority.
- If both entities had active risk assessments, the survivor inherits the higher risk grade until the risk engine re-evaluates.
- The operator UI should surface the merge prominently with a link to the rationale.
- The merge should be flagged for retrospective review in the next evaluation cycle.

### 4.4 Merge rollback

Merges are not physically reversible (the evidence chain has been linked), but they are **logically reversible**: a subsequent split can undo a merge by creating two successor entities from the survivor and redistributing the evidence. The original merge event remains in the audit trail.

---

## 5. Entity Split

### 5.1 When split occurs

A split is triggered when the world model determines that a single entity likely represents two or more distinct physical objects. This can happen because:

- The fusion engine detects bimodal innovations on a track (two distinct objects are being tracked as one).
- Signature evidence reveals that observations attributed to one entity have two distinct signature clusters.
- An operator manually asserts a split.
- A merge is retrospectively determined to have been incorrect.

### 5.2 Split procedure

1. **Create successors**: two (or more) new entity IDs are allocated. These are fresh entities with their own lifecycles.

2. **Partition evidence**: the parent entity's observation history is partitioned among the successors based on the split rationale. Observations that can be attributed to one successor are linked to it; ambiguous observations are linked to both with a split-attribution flag.

3. **Initialise state**: each successor's kinematic state is initialised from the subset of observations attributed to it. If the split is based on diverging tracks, each successor inherits the state of its respective track.

4. **Initialise identity**: each successor starts with a fresh identity belief. Identity candidates from the parent are distributed based on which observations support them. If the parent had a confirmed identity, neither successor automatically inherits it — both start with reduced confidence and the identity must be re-established through evidence accumulation.

5. **Record split event**: a `SplitEvent` is written to the evidence store containing:
   - parent entity ID
   - successor entity IDs
   - split rationale
   - evidence partitioning summary
   - identity state of parent at time of split
   - timestamp
   - policy version

6. **Retire parent**: the parent entity transitions to the Split state. It is no longer active but remains in the evidence store for audit.

7. **Notify downstream**: the world model emits a `WorldEvent::EntitySplit` event.

### 5.3 Evidence chain integrity

After a split, the evidence chain must remain traceable:

- Any query for the parent entity's history returns the full pre-split evidence chain.
- Any query for a successor entity's history returns its post-split evidence plus a link to the parent's pre-split history.
- The split event itself is a first-class evidence record that explains the discontinuity.

---

## 6. Reacquisition

### 6.1 The reacquisition problem

When an entity goes dormant, the platform retains its last-known state and signature. If the same physical object reappears later, the platform should be able to link the new observations to the dormant entity rather than creating a new one.

### 6.2 Reacquisition triggers

A dormant entity is considered for reacquisition when a new candidate entity appears and:

- Its kinematic state is consistent with a plausible continuation of the dormant entity's trajectory (extrapolated with high uncertainty).
- Its signature matches the dormant entity's signature above a configurable threshold.
- Its classification is consistent with the dormant entity's classification.

### 6.3 Reacquisition procedure

1. The reacquisition service queries the dormant entity pool for candidates within a spatial and temporal search window.
2. Each dormant candidate is scored using a weighted combination of positional plausibility, signature similarity, and classification consistency.
3. If the best match exceeds the reacquisition threshold, the dormant entity is promoted back to Active and the new track is associated to it.
4. If multiple dormant candidates score above threshold, the best match is selected and the decision is flagged for operator review.
5. A `ReacquisitionEvent` is recorded with the match score, evidence, and any competing candidates that were considered but rejected.

### 6.4 Failed reacquisition

If no dormant entity matches, the new observations spawn a new entity through the normal Candidate → Active path. This is not a failure — it is the correct outcome when the object is genuinely new. The key is that the platform attempted reacquisition before creating a new entity, so duplicate entity creation is minimised.

---

## 7. Evidence Chain Model

Every state transition produces an evidence record. The evidence chain for an entity is the ordered sequence of these records, providing a complete audit trail from creation to resolution or drop.

### 7.1 Event types

```rust
pub enum EntityLifecycleEvent {
    Created {
        entity_id: String,
        initial_track_id: String,
        initial_state: KinematicState,
        timestamp_utc: i64,
    },
    Confirmed {
        entity_id: String,
        confirmation_evidence: Vec<String>,
        timestamp_utc: i64,
    },
    StateChanged {
        entity_id: String,
        from_state: EntityState,
        to_state: EntityState,
        reason: StateChangeReason,
        evidence_refs: Vec<String>,
        timestamp_utc: i64,
    },
    IdentityUpdated {
        entity_id: String,
        previous_best_label: Option<String>,
        new_best_label: Option<String>,
        previous_confidence: f32,
        new_confidence: f32,
        trigger: IdentityUpdateTrigger,
        evidence_refs: Vec<String>,
        timestamp_utc: i64,
    },
    TrackAssociated {
        entity_id: String,
        track_id: String,
        association_score: f32,
        timestamp_utc: i64,
    },
    TrackDisassociated {
        entity_id: String,
        track_id: String,
        reason: DisassociationReason,
        timestamp_utc: i64,
    },
    Merged {
        survivor_id: String,
        absorbed_id: String,
        rationale: MergeRationale,
        evidence_refs: Vec<String>,
        timestamp_utc: i64,
    },
    Split {
        parent_id: String,
        successor_ids: Vec<String>,
        rationale: SplitRationale,
        evidence_partition: EvidencePartition,
        timestamp_utc: i64,
    },
    Reacquired {
        entity_id: String,
        new_track_id: String,
        match_score: f32,
        dormancy_duration_ms: u64,
        evidence_refs: Vec<String>,
        timestamp_utc: i64,
    },
    Resolved {
        entity_id: String,
        resolution: ResolutionType,
        operator_ref: Option<String>,
        timestamp_utc: i64,
    },
    Dropped {
        entity_id: String,
        reason: DropReason,
        timestamp_utc: i64,
    },
}
```

### 7.2 Evidence chain invariants

The following invariants must hold for every entity:

1. The evidence chain is append-only. Events are never deleted or modified.
2. Every event carries a UTC timestamp and the events are strictly ordered by time.
3. Every state transition has a corresponding event in the chain.
4. Every identity change has a corresponding event with before/after state and triggering evidence.
5. Merge and split events create cross-references between entity chains that are traversable in both directions.
6. The evidence chain, combined with the observation store, must be sufficient to reconstruct the entity's full history during replay.

---

## 8. State Machine Diagram

```mermaid
stateDiagram-v2
    [*] --> Candidate : Track promoted from fusion

    Candidate --> Active : Confirmation criteria met
    Candidate --> Dropped : Confirmation timeout

    Active --> Degraded : Evidence quality drops
    Active --> Occluded : Enters unobservable zone
    Active --> Resolved : Observed exit or operator closure
    Active --> Merged : Merge triggered
    Active --> Split : Split triggered

    Degraded --> Active : Evidence restored
    Degraded --> Dormant : Degradation timeout
    Degraded --> Resolved : Operator closure
    Degraded --> Merged : Merge triggered

    Occluded --> Active : Reappearance observed
    Occluded --> Degraded : Reappearance window exceeded
    Occluded --> Dormant : Extended non-observation

    Dormant --> Active : Reacquisition match
    Dormant --> Dropped : Retention period exceeded

    Merged --> [*] : Absorbed into survivor
    Split --> [*] : Replaced by successors
    Resolved --> [*] : Archived
    Dropped --> [*] : Archived
```

---

## 9. Interaction with Downstream Services

### 9.1 Risk engine

The risk engine consumes entity state and lifecycle events. Key interactions:

- **State-dependent scoring**: a Degraded entity should have its risk grade confidence penalised. An Occluded entity may have its risk grade elevated (loss of visibility in a sensitive zone is itself a risk factor).
- **Merge impact**: when two entities merge, the survivor's risk grade must be re-evaluated immediately using the combined evidence. If both had active risk assessments, the higher grade is retained as a floor until re-evaluation completes.
- **Split impact**: after a split, both successors require fresh risk assessment. Neither inherits the parent's grade automatically.
- **Reacquisition impact**: a reacquired entity retains its historical risk context. If it was previously graded High and then went dormant, the reacquisition event should trigger immediate re-evaluation, not a clean-slate start.

### 9.2 Operator UI

The operator UI must surface lifecycle events in a way that builds, not erodes, trust:

- **Merge and split events** should be prominently displayed with a link to the rationale. Operators need to understand why two things they were tracking separately are now one, or vice versa.
- **Degraded state** should be visually distinct from Active, so operators know the platform's confidence in this entity has dropped.
- **Reacquisition** should be highlighted with the match evidence, so operators can verify the platform's linking decision.
- **Dormant entities** should be hidden by default but accessible via search or filter, so they do not create clutter.

### 9.3 Signature service

The signature service is notified of lifecycle events so it can:

- Update signature associations when entities merge (combine evidence from both).
- Partition signatures when entities split.
- Retain dormant entity signatures for reacquisition matching.
- Invalidate or re-score signatures when identity beliefs change.

---

## 10. Edge Cases and Design Decisions

### 10.1 Cascade merges

Entity A merges into Entity B. Shortly after, Entity B merges into Entity C. The evidence chain must be traversable: querying Entity A's history should eventually reach Entity C as the current survivor. This requires maintaining a merge-forward pointer chain or resolving to the terminal survivor on query.

**Recommended approach**: maintain a `canonical_id` field on every entity that points to the current terminal survivor. Update this field on each merge. Evidence queries follow the canonical_id chain.

### 10.2 Split followed by re-merge

Entity A splits into B and C. Later, B and C are determined to be the same entity again (the split was incorrect). This is handled as a normal merge of B and C. The evidence chain records both the split and the subsequent re-merge, preserving the full decision history.

### 10.3 Concurrent tracks from the same entity

An entity may have multiple concurrent backing tracks (e.g., one from radar, one from video). If these tracks diverge beyond a threshold, this may trigger a review: either the correlation was wrong (and the tracks should be disassociated, potentially splitting the entity) or one sensor has a systematic error.

**Recommended approach**: monitor the innovation between correlated tracks. If the innovation exceeds a configurable threshold for N consecutive updates, flag for review and potentially trigger disassociation.

### 10.4 Entity ID stability

Entity IDs must be stable across the entity's lifetime. They must never be reused after an entity is Dropped or Resolved. This is critical for evidence chain integrity and for external systems that may reference entity IDs.

**Recommended format**: `E-{site_id}-{monotonic_counter}` or a UUID. The format should be chosen during Wave 1 and recorded as an ADR.

---

## 11. Rust Types

### 11.1 Entity state enum

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityState {
    Candidate,
    Active,
    Degraded,
    Occluded,
    Dormant,
    Resolved,
    Merged,
    Split,
    Dropped,
}
```

### 11.2 Entity record

```rust
pub struct WorldEntity {
    pub entity_id: String,
    pub canonical_id: String,
    pub state: EntityState,
    pub backing_track_ids: Vec<String>,
    pub kinematic_state: KinematicState,
    pub classification: Vec<ClassHypothesis>,
    pub identity: IdentityBelief,
    pub signatures: Vec<SignatureRef>,
    pub current_risk: Option<RiskAssessmentRef>,
    pub uncertainty: UncertaintyModel,
    pub created_at_utc: i64,
    pub last_updated_utc: i64,
    pub state_entered_at_utc: i64,
    pub evidence_chain_head: String,
    pub lifecycle_config: LifecycleConfig,
}
```

### 11.3 Lifecycle configuration

```rust
pub struct LifecycleConfig {
    pub confirm_obs_count: u32,
    pub confirm_window_s: f64,
    pub confirm_timeout_s: f64,
    pub degrade_coast_s: f64,
    pub degrade_modality_min: u32,
    pub degrade_identity_min: f32,
    pub dormant_threshold_s: f64,
    pub occlusion_max_s: f64,
    pub dormant_retention_s: f64,
    pub reacq_sig_threshold: f32,
    pub reacq_pos_threshold_m: f64,
}
```

---

## 12. Open Design Questions

To be resolved during Wave 1 and recorded as ADRs:

1. Should dormant entities be spatially indexed for efficient reacquisition queries, and if so, what index structure?
2. What is the maximum merge chain depth before the canonical_id resolution becomes a performance concern?
3. Should operators be able to manually force a merge or split, and if so, what governance controls apply?
4. How should the platform handle an entity that oscillates rapidly between Active and Degraded (state flapping)?
5. Should the entity lifecycle config be per-entity-class, per-site, per-zone, or some combination?
6. What is the retention policy for Dropped entity evidence — indefinite, time-bounded, or storage-bounded?

---

## 13. Relationship to Other Documents

- **Document 03b** (Fusion Deep-Dive): defines the track lifecycle that feeds entity creation and state changes. Track states (tentative, confirmed, coasting, etc.) are the primary triggers for entity lifecycle transitions.
- **Document 04** (Data Contracts): defines the `WorldEntity`, `IdentityBelief`, and `RiskAssessment` types that this document's state machine governs.
- **Document 05** (Learning Pipeline): the signature service depends on entity lifecycle events to manage signature associations.
- **Document 06** (Risk Grading): risk assessment is directly affected by entity state — degraded and occluded entities produce lower-confidence grades.
- **Document 07** (Delivery Plan): entity lifecycle formalisation should be completed in Wave 1, with merge/split handling fully tested by the end of Wave 2.
