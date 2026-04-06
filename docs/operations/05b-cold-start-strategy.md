# 05b. Cold-Start Strategy

## Purpose

This document defines how the Caelix platform behaves when deployed at a new site with no prior data — no historical signatures, no behavioural baselines, no learned entity patterns, and potentially novel entity types. The learning pipeline (document 05) assumes signatures improve over time, and the risk engine (document 06) assumes contextual baselines exist. This document specifies what happens before those assumptions hold.

Cold-start is not a one-time problem. It recurs whenever:

- The platform is deployed at a new site.
- A new sensor modality is added to an existing site.
- A new zone or corridor is defined with no historical traffic data.
- A new entity class appears that the platform has never encountered.
- The platform is reset after a major policy or model change.

Each of these situations requires a deliberate operating posture that balances detection sensitivity against alert volume while the platform accumulates the evidence it needs to operate at steady state.

---

## 1. Cold-Start Phases

The platform transitions through three phases at a new deployment:

### Phase 1: Calibration (Days 1–7)

**Objective**: verify sensor integration, establish coordinate alignment, confirm basic tracking, and begin collecting baseline observations.

**Operating posture**:
- Fusion engine runs normally. Track initiation, association, and state estimation do not depend on prior data.
- Risk engine runs in **observation mode**: all risk factors are evaluated and logged, but only Critical-grade alerts are surfaced to operators. Elevated and High grades are recorded but suppressed from the alert queue.
- The signature store is empty. Identity beliefs will be "unknown" for all entities. This is expected and explicitly communicated to operators.
- All observations, tracks, and grades are stored in the evidence archive. This data becomes the foundation for Phase 2.

**Operator guidance**: operators are informed that the platform is in calibration mode. They should expect no identity-based alerts and should focus on verifying that entities visible to sensors appear correctly on the situational view.

**Exit criteria**:
- All sensor adapters producing valid observations.
- Frame transforms validated (no systematic position offsets between sensors observing the same entity).
- Track initiation and continuity working for basic scenarios (confirmed via manual spot-checks).
- At least 72 hours of continuous observation data collected.
- No Critical infrastructure issues (bus failures, schema errors, fusion crashes).

### Phase 2: Baseline Learning (Weeks 2–4)

**Objective**: build behavioural baselines, populate the signature store, calibrate risk factor weights, and train the operator team.

**Operating posture**:
- Risk engine transitions to **supervised mode**: all grades are surfaced to operators, but with a prominent "baseline period" indicator. Operators are asked to review and annotate alerts at a higher rate than steady state, specifically to provide the feedback the learning pipeline needs.
- The signature store begins accumulating entity signatures. The fast loop (document 05) is active, building retrieval indices and prototype signatures.
- Behavioural baselines are constructed from observed traffic patterns: typical routes, dwell locations, speed distributions, zone crossing frequencies, and time-of-day patterns.
- Risk factor weights may be adjusted based on early operator feedback. If a specific factor is generating excessive false alerts, the policy administrator can tune its weight or threshold with central review.

**Operator guidance**: operators understand that alert volume will be higher than steady state because the platform has not yet learned what is normal. They are encouraged to annotate aggressively — every identity confirmation, benign anomaly flag, and false alert report accelerates the transition to steady state.

**Exit criteria**:
- Signature store contains entries for at least 80% of recurring entity types observed during the period.
- Behavioural baselines established for primary routes and zones (measured by baseline coverage metric; see §3).
- Operator feedback pipeline validated end-to-end (feedback captured, stored, and available for learning curation).
- False alert rate trending downward week-over-week.
- At least one slow-loop training cycle completed and validated in shadow mode.

### Phase 3: Steady State (Week 5+)

**Objective**: normal operations with continuous improvement.

**Operating posture**:
- Risk engine in **full mode**: all grades and alerts surfaced normally. "Baseline period" indicator removed.
- Learning pipeline operating in both fast and slow loops.
- Alert fatigue controls fully active.
- Cross-site signatures (if federated) integrated into the local retrieval index.

**Transition**: the move from Phase 2 to Phase 3 is not automatic. It requires explicit sign-off from the operations lead and the ML owner, confirming that:
- Alert volume is within acceptable bounds (< 20 per operator per hour; see document 06b).
- False alert rate is below 15%.
- Identity stabilisation time is within targets for known entity types.
- Operators report confidence in the platform's outputs.

---

## 2. Component-Specific Cold-Start Behaviour

### 2.1 Fusion engine

The fusion engine has **no cold-start dependency**. Association, state estimation, and track lifecycle management are algorithmic — they operate on current observations and do not require historical data. The fusion engine works identically on day one and day one hundred.

The only fusion-related cold-start concern is **sensor calibration**: if transform chains or noise models are not yet calibrated for the specific deployment, fusion accuracy will be reduced. This is addressed in Phase 1 calibration.

### 2.2 Signature store and re-identification

The signature store starts empty. This means:

- **No re-identification is possible** until signatures are accumulated. Every entity starts as "unknown."
- **The fast loop builds signatures from the first observation cycle.** As soon as an entity has multiple observations across time or modalities, a signature begins forming.
- **Re-identification becomes possible** once an entity departs and a similar entity later appears. The time-to-first-re-ID depends on entity recurrence rate — at a busy port, this may be hours; at a remote substation, it may be weeks.

**Acceleration via federation**: if the site is part of a federated network, shared signatures from other sites are available immediately. An entity known at Site A can be recognised at the new Site B on its first appearance. This is the primary mechanism for reducing cold-start time in federated deployments.

**Acceleration via pre-seeding**: if entity catalogues exist (e.g., vessel databases, aircraft registries, known vehicle inventories), signatures can be pre-seeded from these catalogues before deployment. Pre-seeded signatures have lower initial confidence than learned signatures and are marked as `source: catalogue` in provenance.

### 2.3 Behavioural baselines

Behavioural baselines define what "normal" looks like at a site. Without them, every behaviour is equally anomalous, which means the anomaly-based risk factors (loitering, route deviation, unusual speed) are either disabled or fire constantly.

**Cold-start approach for behavioural baselines**:

1. **Phase 1**: behavioural risk factors are **disabled**. Only spatial factors (zone proximity, boundary crossing) and sensor-trust factors (telemetry consistency, source conflict) are active. These do not require baselines.
2. **Phase 2**: behavioural baselines are constructed from accumulated observation data. The platform builds:
   - Route frequency maps (which paths are commonly taken).
   - Dwell-time distributions per zone (how long entities typically stay).
   - Speed distributions per corridor (what speeds are normal).
   - Time-of-day activity profiles (when is the site busy vs. quiet).
3. **Phase 2, mid-period**: behavioural risk factors are **enabled in shadow mode** — they score entities and log the results, but do not contribute to the operator-visible grade. The ML owner reviews shadow scores to verify that the baselines are reasonable.
4. **Phase 2, late period**: behavioural risk factors are **enabled with elevated thresholds** — they contribute to grades, but the thresholds for triggering Elevated or above are set higher than steady state, reducing false alerts while the baselines mature.
5. **Phase 3**: behavioural risk factors operate at **steady-state thresholds**.

### 2.4 Risk engine

The risk engine must be aware of the cold-start phase and adjust its behaviour accordingly:

| Factor category | Phase 1 | Phase 2 (early) | Phase 2 (late) | Phase 3 |
|---|---|---|---|---|
| Spatial (zone, boundary) | Active | Active | Active | Active |
| Sensor trust (conflict, spoofing) | Active | Active | Active | Active |
| Identity (mismatch, unresolved) | Active but suppressed | Active, elevated thresholds | Active, elevated thresholds | Active, steady-state thresholds |
| Behavioural (loiter, deviation) | Disabled | Shadow mode | Active, elevated thresholds | Active, steady-state thresholds |
| Operational context (site status) | Active | Active | Active | Active |

The phase is a platform-level configuration, not a per-factor toggle. It is set by the operations lead and recorded in the policy bundle.

### 2.5 Operator API and UI

During cold-start, the operator experience layer adapts:

- **Phase indicator**: a persistent visual indicator shows the current cold-start phase (Calibration / Baseline Learning / Steady State) so operators always know the platform's maturity level.
- **Annotation prompts**: during Phase 2, the UI more actively prompts operators for feedback on entities (e.g., "Is this entity known to you?" after identity stabilisation, or "Is this behaviour expected?" when a behavioural factor fires in shadow mode). These prompts are not mandatory but are surfaced more frequently than in steady state.
- **Adjusted alert expectations**: the supervisor dashboard shows expected alert volume ranges for the current phase, so supervisors can distinguish "high alerts because cold-start" from "high alerts because something is wrong."

---

## 3. Metrics for Cold-Start Progress

### 3.1 Readiness metrics

These metrics track the platform's progress from cold-start to steady state:

| Metric | Definition | Phase 2 → Phase 3 threshold |
|---|---|---|
| Signature coverage | Fraction of recurring entity types with at least one stored signature | > 0.80 |
| Baseline coverage | Fraction of defined routes/zones with a statistical baseline (>50 observations) | > 0.70 |
| Re-ID success rate | Fraction of known-entity reappearances correctly linked (measured on annotated subset) | > 0.60 (rising) |
| False alert rate | Fraction of operator-reviewed alerts resolved as false | < 0.20 (falling) |
| Identity stabilisation time | Median time from track confirmation to stable identity (for known entities) | < 120s |
| Behavioural factor accuracy | Fraction of behavioural factor firings confirmed as true anomalies (shadow mode) | > 0.50 |
| Operator feedback rate | Annotations per shift | > 20 (indicating active participation) |

### 3.2 Monitoring dashboard

A dedicated cold-start dashboard shows:

- Current phase and time in phase.
- Readiness metrics with trend lines.
- Projected date for Phase 3 readiness (based on metric trajectory).
- Items blocking phase transition (e.g., "baseline coverage at 0.55, needs 0.70").

---

## 4. New Sensor Modality Cold-Start

When a new sensor modality is added to an existing steady-state site, the platform enters a **partial cold-start** for that modality:

1. The new sensor's adapter is validated in Phase 1 fashion (calibration, transform verification).
2. Cross-sensor correlation for the new modality starts in shadow mode — the correlator scores new-modality tracks against existing tracks but does not merge them into system-level tracks until the correlation accuracy is verified.
3. Signatures begin incorporating the new modality's evidence, but the new modality's contribution to signature similarity is initially downweighted (e.g., 50% of steady-state weight) and gradually increased as the modality accumulates evidence.
4. The ML owner monitors correlation accuracy and signature quality for the new modality and authorises the transition to full integration.

This approach avoids disrupting existing tracking and risk grading while the new modality is validated.

---

## 5. New Zone or Corridor Cold-Start

When a new restricted zone or transit corridor is defined at a steady-state site:

1. Spatial risk factors for the new zone are active immediately (zone proximity, boundary crossing are geometry-based, not data-based).
2. Behavioural baselines for the new zone start from zero. The platform cannot distinguish normal from abnormal behaviour in the new zone until it has observed traffic patterns.
3. Behavioural factors for the new zone follow the same shadow → elevated threshold → steady-state progression as site-level cold-start, but scoped to the specific zone.
4. The zone's behavioural baseline matures independently of other zones. A zone on a busy route may reach steady state in days; a zone in a quiet area may take weeks.

---

## 6. Novel Entity Class Cold-Start

When the platform encounters an entity class it has never seen before:

1. The entity is tracked normally (fusion is class-agnostic).
2. Classification hypotheses will have low confidence because the classifier has no training examples.
3. Identity will be "unknown" with no signature matches.
4. The risk engine grades based on available factors (spatial, sensor-trust, kinematic) but applies an **identity uncertainty penalty** that increases the grade's confidence reduction.
5. The entity is flagged as a **novel class candidate** in the evidence store for ML owner review.
6. If the entity class recurs, operator annotations can provide the initial labels for supervised learning.
7. If the entity class is pre-known (e.g., from a catalogue), a catalogue entry can be created retroactively and signatures back-populated from stored evidence.

---

## 7. Pre-Deployment Preparation

Actions that reduce cold-start duration should be taken before the platform goes live:

### 7.1 Pre-deployment checklist

| Action | Responsibility | Effect on cold-start |
|---|---|---|
| Obtain site survey and zone definitions | Operations lead | Spatial factors active from day one |
| Calibrate sensor transforms using known reference points | Integration engineer | Fusion accuracy from day one |
| Load entity catalogues (vessel DB, aircraft registry, vehicle inventory) | Data engineer | Pre-seeded signatures accelerate re-ID |
| Import shared signatures from federated pool | Federation admin | Cross-site recognition from day one |
| Configure site-class policy (from similar sites) | Policy admin | Reasonable initial factor weights |
| Run simulation scenarios (document 07b) against site geometry | Test engineer | Validate platform behaviour before live deployment |
| Brief operator team on cold-start expectations | Operations lead | Operators prepared for higher annotation load |
| Establish ground-truth annotation workflow | ML owner | Feedback pipeline ready when data starts flowing |

### 7.2 Site similarity transfer

If the new site is similar to an existing site (e.g., another port in the same region), behavioural baselines from the existing site can be used as **priors**:

- Route frequency maps from the similar site are loaded as initial baselines with reduced confidence.
- Speed distributions and dwell-time profiles are loaded as priors.
- The platform treats these transferred baselines as starting points, not ground truth, and updates them as local data accumulates.
- Transferred baselines are marked with `source: site_transfer` in provenance so the ML owner can track when locally learned baselines supersede the transferred ones.

---

## 8. Cold-Start Risk Communication

### 8.1 Stakeholder communication

During cold-start, the platform's capabilities are reduced. This must be communicated clearly to all stakeholders:

**Operations team**: "The platform is tracking entities and evaluating spatial risk, but identity-based and behaviour-based alerting is limited during the first 2–4 weeks. Your annotation feedback directly accelerates this process."

**Security/compliance reviewers**: "Risk grades during the baseline period carry lower confidence. Spatial factors and sensor-trust factors are active, but behavioural anomaly detection requires data accumulation. The platform will reach full capability by [projected date]."

**System owner**: "The platform does not claim full operational effectiveness during cold-start. Phase transition to steady state requires explicit sign-off based on measurable readiness criteria."

### 8.2 Risk grade annotations during cold-start

Every risk assessment produced during Phases 1 and 2 carries a metadata flag:

```rust
pub struct ColdStartContext {
    pub phase: ColdStartPhase,
    pub signature_coverage: f32,
    pub baseline_coverage: f32,
    pub factors_in_shadow: Vec<String>,
    pub factors_with_elevated_threshold: Vec<String>,
}

pub enum ColdStartPhase {
    Calibration,
    BaselineLearning,
    SteadyState,
}
```

This context is included in the risk assessment and visible in the operator UI explanation, so no one mistakes a cold-start grade for a steady-state grade.

---

## 9. Open Design Questions

To be resolved during first deployment and recorded as ADRs:

1. What is the minimum data volume (hours of observation, number of unique entities) required before behavioural baselines are statistically meaningful?
2. Should the Phase 1 → Phase 2 transition be automatic (based on calibration metrics) or manual (operations lead sign-off)?
3. How aggressively should transferred baselines from similar sites be trusted? Should they decay over time if local data contradicts them?
4. Should the platform support a "training deployment" mode where it runs entirely in shadow with no operator-visible outputs, purely to accumulate data before operational go-live?
5. What is the minimum annotation rate from operators needed to make Phase 2 effective? Should the platform enforce minimum annotation targets?
6. How should the cold-start phases interact with the simulation test suite — should cold-start scenarios be part of the canonical test suite (§6 of document 07b)?

---

## 10. Relationship to Other Documents

- **Document 05** (Learning Pipeline): the fast and slow loops defined in document 05 are the mechanisms by which cold-start progresses to steady state. This document specifies the operating posture during the period before those loops have sufficient data.
- **Document 06** (Risk Grading): the risk engine's factor activation, threshold adjustment, and shadow mode during cold-start are extensions of the scoring architecture defined in document 06.
- **Document 06b** (Operator Experience): annotation prompts, phase indicators, and adjusted alert expectations during cold-start are additions to the operator experience defined in document 06b.
- **Document 03d** (Federation): shared signatures and site similarity transfer are federation-enabled acceleration mechanisms for cold-start.
- **Document 07b** (Simulation): simulation scenarios should include cold-start conditions (scenario S-10 tests novel entity types; additional cold-start-specific scenarios should be added).
- **Document 07** (Delivery Plan): the first production deployment will be the platform's first real cold-start. The delivery plan should allocate time for Phase 1 and Phase 2 before declaring operational capability.
