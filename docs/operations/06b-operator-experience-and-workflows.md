# 06b. Operator Experience and Workflow Design

## Purpose

This document specifies how human operators interact with the Caelix platform. The original proposal establishes human-in-the-loop oversight as a core safety principle and document 06 defines the risk grading engine's outputs, but neither specifies what the operator actually sees, decides, or feeds back. This document bridges that gap.

The operator experience is not a UI specification — it does not prescribe pixel layouts or colour palettes. It defines the **information architecture**, **decision workflows**, **feedback mechanisms**, and **fatigue controls** that the operator-facing layer must implement, regardless of the specific UI technology chosen.

Getting this right matters as much as getting fusion right. A technically excellent platform that overwhelms or misleads its operators fails in practice.

---

## 1. Operator Roles

The platform serves distinct operator roles with different needs. The UI must support all of them without forcing a one-size-fits-all interface.

### 1.1 Watch operator

The primary real-time user. Monitors the live environment, responds to alerts, reviews flagged entities, and makes initial triage decisions.

**Needs**: low cognitive load, clear prioritisation, fast triage actions, minimal navigation.

**Typical session**: 4–12 hour shift. Sustained attention with intermittent high-activity periods.

### 1.2 Analyst

Performs deeper investigation into entities, patterns, and incidents. Reviews evidence bundles, compares historical data, and provides identity confirmations or corrections.

**Needs**: rich evidence access, timeline reconstruction, signature comparison tools, annotation capabilities.

**Typical session**: focused investigation lasting 15 minutes to several hours per incident.

### 1.3 Supervisor

Oversees watch operations, manages escalations, reviews operator decisions, and monitors platform health.

**Needs**: summary dashboards, escalation queue, operator activity audit, site-wide and network-wide status.

**Typical session**: intermittent monitoring with deeper engagement during incidents.

### 1.4 Policy administrator

Configures risk policies, zone definitions, allowlists, and escalation rules. Does not typically monitor live operations.

**Needs**: policy editing tools, simulation mode (test a policy change against replay data before activation), version history, diff views.

**Typical session**: periodic configuration sessions, typically outside peak operations.

---

## 2. Information Architecture

### 2.1 Primary views

The operator-facing layer should provide these core views:

**Situational view (watch operator primary)**
A geospatial map showing all active entities in the monitored area, colour-coded by risk grade. Entities at Elevated or above are visually prominent. The map supports zone overlays, sensor coverage indicators, and entity trail rendering.

**Entity detail view (analyst primary)**
A focused view of a single entity showing: current kinematic state, identity belief with candidate labels and confidence, risk grade with contributing factors, evidence timeline, signature summary, and lifecycle history (including merges, splits, and reacquisitions).

**Alert queue (watch operator primary)**
A prioritised list of entities requiring operator attention. Sorted by risk grade (descending), then by time since the grade was assigned (ascending, so older unreviewed alerts surface). Each alert shows a one-line summary: entity ID, risk grade, confidence, primary factor, and time since flagged.

**Investigation workspace (analyst primary)**
A multi-panel view for comparing entities, reviewing evidence side by side, and annotating findings. Supports pinning multiple entities for comparison, timeline synchronisation across entities, and signature similarity exploration.

**Dashboard (supervisor primary)**
Summary metrics: active entity count by grade, alert queue depth and age, operator response times, sensor health, platform latency, and policy version status. For federated deployments, includes cross-site summary.

**Policy editor (administrator primary)**
Zone geometry editor, factor weight configuration, allowlist/watchlist management, and policy simulation mode. All changes are versioned and require approval before activation.

### 2.2 Information density principles

The operator interface must manage information density carefully:

- **The situational view should be sparse by default.** Show entity positions and risk-grade colour. Everything else is available on hover or click, not displayed permanently.
- **The alert queue should show one line per alert.** Detail is one click away but never forced.
- **The entity detail view can be dense** because the operator has chosen to focus on this entity. Dense is acceptable; cluttered is not.
- **Numbers that matter should be large. Numbers for context should be small.** Risk grade and confidence are primary. Policy version and schema version are secondary.

### 2.3 Colour and visual coding

Risk grades map to a consistent colour scheme across all views:

| Grade | Colour intent | Notes |
|---|---|---|
| Low | Muted / neutral | Should not attract attention |
| Guarded | Cool accent | Noticeable on inspection but not attention-grabbing |
| Elevated | Warm / amber | Should draw the eye in the situational view |
| High | Strong warm / orange | Immediately visible |
| Critical | Red / high-contrast | Unmissable; may pulse or animate briefly on first appearance |

Confidence is represented separately — never by modifying the grade colour. A high-risk, low-confidence entity should look high-risk (red/orange) with a distinct confidence indicator (e.g., a dashed outline, a confidence bar, or a textual annotation).

Entity state (Active, Degraded, Occluded, Dormant) should be distinguishable but subordinate to risk grade in visual hierarchy.

---

## 3. Decision Workflows

### 3.1 Core workflow: alert triage

This is the most frequent operator workflow and must be optimised for speed and accuracy.

```
Alert appears in queue
        │
        ▼
Operator reads one-line summary
        │
        ▼
Operator opens entity detail (one click)
        │
        ├── Sufficient context → Make decision
        │       │
        │       ├── Acknowledge: "I've seen this, monitoring passively"
        │       ├── Escalate: "This needs supervisor/on-site attention"
        │       ├── Resolve: "This is benign / explained / departed"
        │       └── Investigate: "I need to look deeper" → Investigation workspace
        │
        └── Insufficient context → Request enrichment
                │
                ├── Request evidence bundle
                ├── Request signature comparison
                ├── Request historical entity trail
                └── Request cross-site history (federated)
```

**Design target**: an operator should be able to triage a typical Elevated alert in **under 30 seconds** from alert appearance to decision. This requires:

- One click from alert queue to entity detail.
- All primary decision information visible without scrolling.
- Decision actions available as persistent buttons, not buried in menus.
- The entity detail view pre-loads evidence and explanation so there is no wait after the click.

### 3.2 Triage actions

Each triage action has specific semantics and consequences:

**Acknowledge**
The operator has reviewed the alert and considers it noted but not actionable at this time. The entity remains in the alert queue at reduced visual priority. A re-evaluation that produces a higher grade will re-promote it.

Recorded as: `OperatorAction::Acknowledge { entity_id, operator_id, timestamp, note: Option<String> }`

**Escalate**
The operator considers this alert important enough for supervisor or on-site attention. The alert is pushed to the escalation queue with the operator's assessment note. The entity's risk grade is not changed — escalation is a workflow action, not a scoring override.

Recorded as: `OperatorAction::Escalate { entity_id, operator_id, timestamp, target_role, note: String }`

**Resolve**
The operator determines the alert is no longer warranted. This may be because the entity has departed, because the operator has identified it as benign, or because the triggering condition has passed. Resolution requires a reason selection (from a controlled vocabulary) and an optional free-text note.

Recorded as: `OperatorAction::Resolve { entity_id, operator_id, timestamp, reason: ResolutionReason, note: Option<String> }`

**Investigate**
The operator needs more information before making a decision. This opens the investigation workspace for the entity and pauses the alert's age timer (so the operator is not penalised in queue metrics for time spent investigating).

Recorded as: `OperatorAction::Investigate { entity_id, operator_id, timestamp }`

### 3.3 Resolution reasons (controlled vocabulary)

Using a controlled vocabulary for resolution reasons enables structured feedback to the learning pipeline:

| Reason code | Meaning | Learning signal |
|---|---|---|
| `benign_known` | Entity positively identified as known/authorised | Positive identity confirmation |
| `benign_pattern` | Behaviour is normal for this context | Contextual baseline reinforcement |
| `departed` | Entity has left the monitored area | No learning signal |
| `sensor_artifact` | Alert was caused by sensor noise or artefact | Negative example for detection model |
| `policy_overshoot` | Policy is too sensitive for this scenario | Policy tuning signal |
| `duplicate` | Alert duplicates another alert for the same entity | Deduplication feedback |
| `other` | None of the above (free-text note required) | Manual review for learning relevance |

### 3.4 Grade disagreement workflow

When an operator disagrees with the platform's risk grade, the platform must capture this disagreement as structured feedback, not just allow the operator to override the grade.

```
Operator views risk grade and explanation
        │
        ▼
Operator disagrees
        │
        ▼
Operator selects "Challenge grade"
        │
        ▼
Platform asks: "Which factors do you disagree with?"
        │
        ▼
Operator selects one or more factors and provides assessment
        │
        ├── "This factor is wrong" (with reason)
        ├── "This factor is correct but overweighted"
        ├── "A relevant factor is missing"
        └── "The identity is wrong, which changes the grade"
        │
        ▼
Platform records the challenge as structured feedback
        │
        ▼
Supervisor reviews challenged grades in the escalation queue
        │
        ▼
Supervisor either:
        ├── Upholds the platform grade (with note)
        └── Overrides the grade (with justification + expiry time)
```

Grade overrides are **temporary** by default. They expire after a configurable period (default: 1 hour) or when the entity's next full re-evaluation occurs, whichever comes first. This prevents stale overrides from persisting indefinitely.

All grade challenges and overrides are first-class entries in the evidence chain and feed the learning pipeline as high-value training signals.

---

## 4. Evidence Presentation

### 4.1 The evidence timeline

The entity detail view centres on a **temporal evidence timeline**: a chronological visualisation of every significant event in the entity's history.

Timeline entries include:
- First detection and track initiation
- Sensor observations (collapsed by default; expandable)
- State transitions (Candidate → Active, Active → Degraded, etc.)
- Identity belief changes (with before/after confidence)
- Risk grade changes (with explanation diffs)
- Merge and split events (with links to related entities)
- Operator actions (acknowledge, escalate, resolve, challenge)
- Reacquisition events (with match evidence)

The timeline supports:
- **Zoom**: from seconds (individual observations) to hours (session overview).
- **Filtering**: by event type, by sensor source, by risk-relevance.
- **Playback**: synchronised replay of the entity's trajectory on the map with the timeline scrubbed to the corresponding time.

### 4.2 Explanation presentation

Risk grade explanations (from document 06) must be presented in a way that operators can absorb in seconds, not minutes.

**Recommended format**:

```
┌─────────────────────────────────────────────────┐
│  Entity E-1023          Grade: HIGH (0.83)      │
│                         Confidence: 0.74        │
│─────────────────────────────────────────────────│
│  PRIMARY FACTORS                                │
│  ● Restricted-buffer approach         [0.91]    │
│  ● Unresolved identity gap            [0.78]    │
│  ● Route deviation from corridor      [0.72]    │
│                                                 │
│  CONFIDENCE REDUCTION                           │
│  ▼ Intermittent thermal input loss    [-0.12]   │
│                                                 │
│  CHANGED SINCE LAST ASSESSMENT                  │
│  ▲ Route deviation (new factor)                 │
│  ─ Restricted-buffer (unchanged)                │
│                                                 │
│  Policy: rgp-1.4.2                              │
│  Evidence: 4 observations, 2 signatures         │
│  [View full evidence] [Challenge grade]         │
└─────────────────────────────────────────────────┘
```

Key design decisions:
- Factors are ordered by contribution to the grade, not alphabetically.
- Each factor shows its individual score.
- Confidence reductions are shown separately from grade factors — this reinforces the severity/confidence distinction.
- Changes since the last assessment are highlighted explicitly so the operator knows what's new.
- The policy version is always visible for audit.

### 4.3 Signature comparison

When the operator needs to verify an identity match, the investigation workspace should support side-by-side signature comparison:

- Visual embeddings rendered as representative image crops (if available).
- Radar signature overlays.
- Kinematic profile comparison (speed/heading/maneuver patterns).
- Similarity scores per modality.
- Composite similarity score with confidence.

The comparison should clearly indicate which modalities agree and which disagree, helping the operator focus their verification effort.

---

## 5. Feedback Capture

### 5.1 Why feedback matters

Operator feedback is the highest-quality learning signal the platform receives. Unlike automated metrics, operator feedback captures semantic understanding: "this is a false merge because I can see two distinct objects" or "this route deviation is normal during construction."

The platform must make feedback easy to provide and structured enough to be useful for learning.

### 5.2 Feedback types

| Feedback type | Trigger | Captured data | Learning use |
|---|---|---|---|
| Identity confirmation | Operator positively identifies an entity | Confirmed label, evidence supporting the confirmation | Positive training example for re-ID |
| Identity correction | Operator determines the platform's identity is wrong | Correct label (if known), reason for correction | Hard negative example for re-ID |
| False merge report | Operator determines a merge was incorrect | Which entity should be split, why | Association tuning; track lifecycle tuning |
| False split report | Operator determines a split was incorrect | Which entities should be merged, why | Association tuning |
| Benign anomaly annotation | Operator marks a flagged behaviour as normal for context | Entity ID, behaviour type, contextual explanation | Contextual baseline update |
| Sensor quality flag | Operator notices a sensor producing bad data | Sensor ID, nature of problem, affected time window | Sensor trust adjustment; detection model feedback |
| Grade challenge | Operator disagrees with the risk grade | Factor-level disagreement (see §3.4) | Policy tuning; factor weight calibration |

### 5.3 Annotation workflow

Annotations should be:

- **Fast**: completable in under 15 seconds for common cases (identity confirmation, benign anomaly).
- **Structured**: using controlled vocabularies and selectable options, not free-text-only.
- **Contextual**: the annotation interface should pre-populate with the entity's current state and the factors being annotated, so the operator doesn't need to re-describe what the platform already knows.
- **Optional-depth**: a quick annotation (one click + reason code) is always available. A detailed annotation (free text, additional evidence references, cross-entity links) is available but never required.

### 5.4 Feedback pipeline

```
Operator provides feedback
        │
        ▼
Feedback recorded in evidence store
(with operator ID, timestamp, entity state at time of feedback)
        │
        ▼
Feedback classified by type and confidence
        │
        ├── High-confidence feedback (identity confirmation, false merge with evidence)
        │       → Directly enters curated training set
        │
        └── Lower-confidence feedback (benign anomaly, grade challenge)
                → Enters review queue for analyst or ML owner validation
                        │
                        ▼
                Validated feedback enters training set
```

All feedback, regardless of confidence, is stored in the evidence chain. Only validated feedback enters the training pipeline.

---

## 6. Alert Fatigue Controls

### 6.1 The problem

Alert fatigue is the primary failure mode for operator-facing systems. When operators receive too many alerts, or too many low-value alerts, they begin ignoring all alerts — including the ones that matter.

The Caelix platform has multiple layers of defence against alert fatigue, spanning the risk engine (document 06), the entity lifecycle (document 04b), and the operator experience layer.

### 6.2 Engine-level controls (recapped from document 06)

- **Hysteresis**: risk grades include a hysteresis band so that an entity oscillating near a threshold doesn't repeatedly cross it. An entity must exceed the threshold by a configurable margin to upgrade, and must fall below the threshold by a different margin to downgrade.
- **Debouncing**: repeated low-value events from the same entity within a configurable window produce at most one alert.
- **Route-aware suppression**: entities following known, approved routes are suppressed from alerting unless they deviate.

### 6.3 Operator-experience-level controls

**Alert consolidation**
Multiple alerts from the same entity are consolidated into a single queue entry showing the highest current grade. The operator does not see N separate alerts for N grade changes — they see one entry with the current state.

**Alert grouping**
Alerts for entities that are spatially or temporally related (e.g., a convoy of vehicles, a cluster of drones) can be grouped into a single composite alert. The operator triages the group, not each member individually. Group membership is suggested by the platform but overridable by the operator.

**Shift-calibrated thresholds**
The alerting threshold can be adjusted by shift context. During periods of expected high activity (shift changes, scheduled operations), the threshold for Elevated alerts can be temporarily raised to avoid flooding the queue with expected behaviour. This is a policy-level control, not an ad-hoc operator action, and is logged.

**Alert rate monitoring**
The platform monitors the alert arrival rate and the operator's triage rate. If the arrival rate significantly exceeds the triage rate for a sustained period, the platform:
1. Notifies the supervisor.
2. Optionally auto-acknowledges the lowest-grade alerts with a "bulk-acknowledged due to volume" annotation.
3. Logs the event for post-shift review.

**Resolved-entity learning**
When an operator resolves an entity as `benign_known` or `benign_pattern`, the platform uses this feedback to suppress future alerts for similar entities or patterns. This is mediated through the learning pipeline — not as a direct suppression rule — so the improvement is durable and auditable.

### 6.4 Alert burden metrics

The platform should track and surface:

| Metric | Measurement | Target |
|---|---|---|
| Alerts per operator per hour | Count of new alert queue entries | < 20 during normal operations |
| Alert triage time (median) | Time from alert appearance to operator action | < 30 seconds for Elevated; < 60 seconds for Guarded |
| Alert queue depth | Number of un-triaged alerts | < 10 at any time during normal operations |
| Alert resolution rate | Percentage of alerts resolved within shift | > 95% |
| False alert rate | Percentage of alerts resolved as sensor_artifact, policy_overshoot, or duplicate | < 15% (triggers policy review if exceeded) |

These metrics feed the supervisor dashboard and are used for continuous improvement of both the risk engine and the operator workflow.

---

## 7. Merge and Split Operator Experience

Merge and split events are among the most confusing things an operator can encounter. Two entities they were tracking separately are suddenly one, or one entity becomes two. The operator experience must make these transitions understandable and verifiable.

### 7.1 Merge notification

When a merge occurs, the operator sees:

- A prominent notification in the alert queue: "Entity E-1024 merged into Entity E-1019."
- The notification links to a merge detail view showing: the two entities' positions and trajectories at the time of merge, the evidence that triggered the merge (kinematic overlap, signature match, operator action), and the resulting survivor entity's updated state.
- The absorbed entity's marker on the situational map animates briefly to indicate the merge (e.g., moves toward the survivor and fades).

### 7.2 Split notification

When a split occurs, the operator sees:

- A notification: "Entity E-1019 split into Entity E-1030 and Entity E-1031."
- The notification links to a split detail view showing: the parent entity's state at the time of split, the evidence triggering the split, and the two successor entities' initial states.
- On the map, the single marker separates into two markers with a brief animation.

### 7.3 Operator-initiated merge and split

Operators (with appropriate permissions) can manually trigger a merge or split:

**Manual merge**: the operator selects two entities on the map or in the entity list and chooses "Merge." The platform asks for a reason (from a controlled vocabulary: "same physical object," "tracking artefact," "other") and a note. The merge follows the standard procedure from document 04b.

**Manual split**: the operator selects an entity and chooses "Split." The platform asks the operator to indicate (by clicking on the map or selecting from recent detections) where the two successor entities should be initialised. The split follows the standard procedure from document 04b.

Both actions require supervisor approval if the entity has a risk grade of High or Critical.

---

## 8. Degraded Mode Operator Experience

When the platform is operating in a degraded state (sensor loss, compute pressure, connectivity issues), the operator must be clearly informed without being overwhelmed.

### 8.1 Degradation indicators

- **Sensor health bar**: a compact indicator showing the status of each sensor source (green/amber/red). Visible at all times in the situational view header. Details on hover.
- **Coverage overlay**: an optional map overlay showing current sensor coverage. Areas with reduced coverage are shaded to indicate confidence reduction.
- **Entity confidence indicators**: entities whose confidence has been penalised due to degradation show a distinct visual treatment (e.g., dashed outline instead of solid).
- **Platform health summary**: a compact indicator showing fusion latency, risk engine queue depth, and connectivity status. Visible in the header. Expands to the full dashboard on click.

### 8.2 Degradation notifications

When a degradation event occurs that materially affects operational capability:

- A notification appears in the alert queue (distinct from entity alerts — use a different icon/colour).
- The notification states what is degraded, since when, and what the operational impact is (e.g., "Radar-02 offline since 14:23. North sector coverage reduced. Entity confidence in north sector penalised by ~20%.").
- The notification persists until the degradation is resolved or acknowledged by the operator.

---

## 9. Replay and Review Mode

Operators and analysts need to review past incidents. The replay mode re-renders the situational view, entity states, and risk grades as they existed at a historical point in time.

### 9.1 Replay capabilities

- **Time scrubbing**: the operator can move freely through time, with the map and all views updating to reflect the platform state at the selected time.
- **Playback**: forward playback at configurable speed (1×, 2×, 5×, 10×, 0.5×).
- **Entity focus**: lock the view to a specific entity's trajectory and timeline.
- **Annotation overlay**: operator actions taken during the original live period are visible in replay, enabling review of operator decisions.
- **Comparison mode**: view the replay with a current model/policy alongside the original model/policy to see how scoring would differ.

### 9.2 Replay limitations

Replay should clearly indicate when the operator is viewing historical data, not live data. A persistent visual indicator (e.g., a timestamp banner, a tinted overlay, or a "REPLAY" watermark) prevents confusion.

---

## 10. Accessibility and Shift Considerations

### 10.1 Visual accessibility

- Risk grade colours must be distinguishable by operators with colour vision deficiency. Use shape and label in addition to colour (e.g., circle for Low, triangle for Elevated, diamond for Critical).
- Text must meet WCAG AA contrast ratios.
- The UI must support dark mode (for night-shift operations in low-light control rooms) and light mode.

### 10.2 Shift handover

The platform should support structured shift handover:

- A **shift summary** auto-generated at handover time: key events, unresolved alerts, active investigations, degradation status, and operator notes.
- The incoming operator can review the summary before accepting the watch.
- The handover is recorded with both operators' IDs and timestamp.

---

## 11. Rust and API Implications

### 11.1 Operator API contract

The operator API (the `operator-api` crate) must support:

```rust
pub trait OperatorApi {
    // Entity queries
    async fn get_active_entities(&self, filter: EntityFilter) -> Vec<EntitySummary>;
    async fn get_entity_detail(&self, entity_id: &str) -> EntityDetail;
    async fn get_entity_timeline(&self, entity_id: &str, range: TimeRange) -> Vec<TimelineEvent>;

    // Alert management
    async fn get_alert_queue(&self, filter: AlertFilter) -> Vec<AlertEntry>;
    async fn acknowledge_alert(&self, entity_id: &str, action: AcknowledgeAction) -> Result<(), ApiError>;
    async fn escalate_alert(&self, entity_id: &str, action: EscalateAction) -> Result<(), ApiError>;
    async fn resolve_alert(&self, entity_id: &str, action: ResolveAction) -> Result<(), ApiError>;

    // Feedback
    async fn submit_feedback(&self, feedback: OperatorFeedback) -> Result<(), ApiError>;
    async fn challenge_grade(&self, entity_id: &str, challenge: GradeChallenge) -> Result<(), ApiError>;

    // Merge and split
    async fn request_merge(&self, entity_a: &str, entity_b: &str, rationale: MergeRequest) -> Result<(), ApiError>;
    async fn request_split(&self, entity_id: &str, split_spec: SplitRequest) -> Result<(), ApiError>;

    // Subscriptions
    async fn subscribe_entity_updates(&self, filter: EntityFilter) -> UpdateStream;
    async fn subscribe_alerts(&self, filter: AlertFilter) -> AlertStream;

    // Replay
    async fn get_historical_state(&self, timestamp: i64) -> WorldSnapshot;
    async fn get_entity_history(&self, entity_id: &str, range: TimeRange) -> Vec<EntitySnapshot>;
}
```

### 11.2 Event push model

The operator UI must receive real-time updates without polling. The operator API should support:

- **WebSocket subscriptions** for entity state changes and alert events.
- **Server-sent events (SSE)** as a fallback for environments where WebSocket is unavailable.
- **Subscription filtering** so the UI only receives events relevant to the operator's current view (e.g., only entities in the visible map extent, only alerts above a threshold).

---

## 12. Open Design Questions

To be resolved during Wave 4 (or earlier if UX prototyping begins sooner) and recorded as ADRs:

1. Should the alert queue be a flat list or support hierarchical grouping (by zone, by entity class, by risk grade)?
2. What is the right granularity for the evidence timeline — per-observation (high fidelity but overwhelming) or per-event (lower fidelity but manageable)?
3. Should the operator be able to create custom map overlays and zone annotations, or is this reserved for the policy administrator?
4. How should the UI handle the transition from a single-site view to a federated multi-site view — separate applications, or a single application with a site selector?
5. What is the minimum display resolution and form factor supported — will operators use standard monitors, large wall displays, or tablet devices?
6. Should the platform support collaborative investigation (two analysts working the same entity simultaneously with shared annotations)?

---

## 13. Relationship to Other Documents

- **Document 04b** (Entity Lifecycle): merge, split, and reacquisition events from the lifecycle state machine are surfaced through the operator experience defined here.
- **Document 06** (Risk Grading): the explanation output format and factor structure defined in document 06 are rendered by the UI patterns specified here.
- **Document 03c** (Latency Budgets): the operator UI update target (≤ 150 ms sensor-to-screen) is a constraint on the API push model and subscription system.
- **Document 03d** (Federation): the federated operator view described in the federation document is the multi-site extension of the single-site operator experience defined here.
- **Document 05** (Learning Pipeline): operator feedback captured through the workflows here feeds the learning pipeline's curation and training processes.
- **Document 08** (Infrastructure): the operator API's availability and latency requirements must be included in the platform's observability and SLA model.
