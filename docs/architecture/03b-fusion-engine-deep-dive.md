# 03b. Fusion and Association Engine — Deep Dive

## Purpose

This document expands on the fusion engine outlined in document 03 (Platform Architecture). The fusion subsystem is the most algorithmically complex component in the platform. It is responsible for reconciling noisy, asynchronous, heterogeneous sensor observations into stable, continuous entity tracks with well-characterised uncertainty.

Getting fusion wrong undermines everything downstream: identity becomes unreliable, risk grades become noisy, and operator trust erodes. This document specifies the architectural approach in enough detail to guide implementation and survive a technical design review.

---

## 1. Problem Characterisation

The fusion engine must solve several interdependent problems simultaneously:

- **Measurement-to-track association**: which observation belongs to which existing track?
- **Track initiation**: when should a new set of unassociated observations become a candidate track?
- **State estimation**: given associated observations, what is the best estimate of an entity's kinematic state?
- **Track lifecycle management**: when are tracks confirmed, merged, split, coasted, or dropped?
- **Uncertainty propagation**: how does confidence evolve as evidence accumulates or goes missing?
- **Heterogeneous sensor fusion**: how are observations with different rates, latencies, coordinate frames, and noise profiles combined into a single state estimate?

These problems interact. A poor association decision corrupts state estimation. A poor state estimate degrades future association. The design must account for this coupling.

---

## 2. Association Strategy

### 2.1 Recommended approach: Multi-Hypothesis Tracking (MHT)

For a platform that explicitly treats identity as belief and must support audit and replay, **Multi-Hypothesis Tracking** is the recommended primary association strategy.

**Why MHT over alternatives:**

| Approach | Strengths | Weaknesses in this context |
|---|---|---|
| Global Nearest Neighbour (GNN) | Simple, fast | Hard commits to assignments; no deferred ambiguity; poor in clutter |
| Joint Probabilistic Data Association (JPDA) | Handles clutter well; soft assignment | Single-track focus; struggles with closely spaced targets; no deferred decisions |
| Multi-Hypothesis Tracking (MHT) | Defers ambiguous assignments; maintains hypothesis trees; supports retroactive correction | Computationally expensive; requires pruning discipline |

MHT aligns with the platform's core philosophy because:

- It defers commitment when evidence is ambiguous, rather than forcing a hard assignment.
- It maintains competing hypotheses that can be scored and pruned as evidence accumulates.
- It supports retroactive correction — when a later observation clarifies an earlier ambiguity, the hypothesis tree can be resolved without ad-hoc track surgery.
- It produces a natural audit trail: the hypothesis tree itself is inspectable evidence.

### 2.2 Hypothesis management

Unconstrained MHT is computationally intractable. The implementation must enforce:

- **Tree depth limit**: maximum number of scans (time steps) over which hypotheses are maintained before forced resolution. Recommended starting point: 5–8 scans, tunable per deployment.
- **Hypothesis count cap**: maximum number of active hypotheses per track cluster. Recommended starting point: 50–200, with adaptive reduction under load.
- **Probability-ratio pruning**: hypotheses below a configurable likelihood ratio threshold relative to the best hypothesis are pruned.
- **N-scan-back pruning**: once all hypotheses agree on an assignment N scans ago, the resolved portion of the tree is collapsed and committed.
- **Merge-on-convergence**: when two hypothesis branches converge to effectively identical state estimates, they are merged and their probabilities combined.

### 2.3 Gating

Before computing association likelihoods, observations must pass a gating test to avoid wasting computation on implausible pairings.

**Recommended gating strategy: covariance-scaled ellipsoidal gate.**

For a predicted track state with covariance P and an observation with measurement noise R, the innovation covariance is S = HPHᵀ + R, where H is the measurement model Jacobian. An observation passes the gate if its Mahalanobis distance from the predicted measurement is below a threshold χ² value for the measurement dimensionality.

Recommended gate probability: 0.9999 (i.e., the gate should reject fewer than 0.01% of true associations under the assumed noise model). This is deliberately generous — the gate's job is to eliminate obviously impossible pairings, not to make association decisions.

**Modality-specific gating considerations:**

- **Radar**: gate on range, range-rate, and azimuth. Elevation gating if available.
- **EO/IR video**: gate on image-plane position and, if available, estimated range from stereo or monocular depth.
- **LiDAR**: gate on 3D position directly.
- **ADS-B / AIS telemetry**: gate on reported position, but apply a wider gate if the source has low trust tier, since reported positions may be spoofed or stale.
- **Geofence events**: not gated in the traditional sense; zone events are associated to tracks whose state estimates place them within or near the relevant zone geometry.

### 2.4 Association likelihood

For observations that pass the gate, compute the association log-likelihood using the standard Gaussian innovation likelihood:

```
ln L(z | track) = -0.5 * (dᵀ S⁻¹ d + ln|S| + k ln(2π))
```

where d is the innovation (measurement minus predicted measurement), S is the innovation covariance, and k is the measurement dimensionality.

For cross-modal associations (e.g., correlating a radar track with a video detection), the likelihood computation must account for the different measurement spaces. This is handled by projecting both into a common state space and computing the likelihood in that space, or by using separate measurement models per sensor and combining the likelihoods multiplicatively.

---

## 3. State Estimation

### 3.1 Recommended approach: Unscented Kalman Filter (UKF)

The platform tracks entities in 3D geospatial space with potentially nonlinear dynamics (turning, climbing, accelerating) and nonlinear measurement models (bearing-only sensors, coordinate transforms involving Earth curvature). A standard EKF linearises these, which introduces errors in high-curvature regimes.

The **Unscented Kalman Filter** is recommended as the primary estimator because:

- It handles nonlinear dynamics and measurement models without requiring Jacobian derivation.
- It provides better covariance estimates than EKF in nonlinear regimes.
- It is deterministic (unlike particle filters), which supports replay reproducibility.
- Its computational cost is manageable for the expected track counts.

**When to consider alternatives:**

- **EKF** may be used for tracks with near-linear dynamics (e.g., long straight-line vessel transits) where the computational savings matter at scale.
- **Particle filters** should be reserved for specific scenarios where the state distribution is strongly non-Gaussian — for example, a track that might be on one of two discrete roads, producing a bimodal position distribution. Particle filters are not recommended as the default because they are non-deterministic (absent seed control) and expensive.

### 3.2 State vector

The recommended baseline state vector for a tracked entity:

```
x = [px, py, pz, vx, vy, vz, ax, ay, az, ψ, ψ̇]
```

Where:
- `px, py, pz` — position in the local tangent frame (ENU or NED)
- `vx, vy, vz` — velocity
- `ax, ay, az` — acceleration (optional; include for maneuvering targets)
- `ψ` — heading
- `ψ̇` — turn rate

The state vector should be configurable per entity class. A vessel on the surface may not need pz, vz, az. An aircraft will use the full vector. A pedestrian may use a reduced-order model.

### 3.3 Process models

The fusion engine should support multiple process (dynamics) models and select among them using an Interacting Multiple Model (IMM) estimator:

- **Constant velocity (CV)**: default for steady-state motion.
- **Constant acceleration (CA)**: for entities in transition (accelerating, climbing, descending).
- **Coordinated turn (CT)**: for entities executing turns at approximately constant speed and turn rate.
- **Stationary**: for entities at rest or dwell.

The IMM maintains a probability over which process model is active, updates these probabilities each cycle based on innovation consistency, and mixes the resulting state estimates. This avoids the problem of a single model either over-smoothing maneuvers or over-reacting to noise.

### 3.4 Measurement models

Each sensor modality requires a measurement model H(x) that maps the state vector into the sensor's measurement space.

| Sensor | Measurement space | Notes |
|---|---|---|
| Radar | Range, azimuth, elevation, range-rate | Nonlinear in position; range-rate provides direct velocity information |
| EO/IR (monocular) | Bearing (azimuth, elevation) + bounding box | Range-unobservable without priors or ground-plane assumptions |
| EO/IR (stereo/calibrated) | 3D position estimate | Quality depends heavily on baseline and calibration |
| LiDAR | 3D point cloud centroid + extent | Directly in Cartesian space; usually high-accuracy position |
| ADS-B / AIS | Reported lat/lon/alt + velocity + heading | Self-reported; must carry trust weighting |
| Geofence | Zone containment assertion | Not a metric measurement; contributes to context, not state estimation |

### 3.5 Sensor-specific noise modelling

Each sensor instance should carry a calibrated noise model (R matrix) that is:

- derived from manufacturer specs as a baseline
- refined by field calibration
- potentially dynamic (e.g., radar noise may increase in heavy rain; video measurement noise may increase at range or in low light)
- versioned and stored with the calibration bundle

The fusion engine should query noise parameters from the calibration service rather than hardcoding them.

### 3.6 Asynchronous update handling

Sensors do not report at the same rate or at the same time. The fusion engine must handle this gracefully.

**Recommended approach: measurement-driven update with predict-to-measurement-time.**

When an observation arrives at time t_obs:

1. Predict the track state forward from its last update time to t_obs.
2. Perform the measurement update at t_obs.
3. Store the updated state with timestamp t_obs.

This avoids the need for a fixed fusion cycle rate and naturally accommodates sensors with wildly different update rates (e.g., radar at 1 Hz, video at 25 Hz, ADS-B at 0.5 Hz).

**Out-of-sequence measurement (OOSM) handling:**

Observations may arrive late due to processing delay or network latency. The engine should support:

- **Buffered reprocessing**: if the delay is within a short window (configurable, e.g., 2 seconds), retroactively insert the measurement and re-propagate the state.
- **Approximate OOSM update**: for longer delays where full reprocessing is too expensive, use an approximate method (e.g., the Bar-Shalom–Chen algorithm) to incorporate the late measurement into the current state without full replay.
- **Discard with logging**: if the observation is older than the OOSM window, log it as late-arrival evidence but do not attempt to incorporate it into the state estimate. It remains available in the evidence trail for replay.

---

## 4. Track Lifecycle

### 4.1 Track states

Every track follows a state machine governing its lifecycle. The following states are defined:

- **Tentative**: initiated from unassociated observations; not yet confirmed. Requires N-of-M association hits within a time window to promote.
- **Confirmed**: sufficient evidence to treat as a real entity. Visible to downstream services (world model, risk engine).
- **Coasting**: no observations received for a configurable period. State is predicted forward with growing uncertainty. Not yet dropped.
- **Occluded**: the entity is expected to be temporarily unobservable (e.g., behind a structure, in a radar shadow). Distinguished from coasting by contextual evidence.
- **Dormant**: coasting duration exceeded a threshold but the entity is retained at low priority for potential reacquisition.
- **Dropped**: no reacquisition within the dormant window. Track is closed and archived.
- **Merged**: this track has been subsumed into another. The merge is recorded with lineage.
- **Split**: this track has been divided into two or more successor tracks. The split is recorded with lineage.

### 4.2 Transition rules

```
Tentative → Confirmed:     N of M observations associated within T seconds
Tentative → Dropped:       Fewer than N of M within T seconds
Confirmed → Coasting:      No association for C seconds
Coasting → Confirmed:      New association received
Coasting → Occluded:       Contextual evidence suggests occlusion (e.g., entered known shadow zone)
Coasting → Dormant:        Coasting duration exceeds D seconds
Occluded → Confirmed:      Observation received after expected reappearance
Occluded → Dormant:        No reappearance within expected window
Dormant → Confirmed:       Reacquisition via signature match or positional correlation
Dormant → Dropped:         Dormancy exceeds maximum retention period
Confirmed → Merged:        Two tracks determined to represent the same entity
Confirmed → Split:         Evidence indicates track represents multiple entities
```

All transition parameters (N, M, T, C, D, etc.) should be configurable per entity class, per site, and per sensor environment.

### 4.3 Initiation logic

Track initiation uses a **multi-frame** approach:

1. Unassociated observations are held in a **candidate pool**.
2. The pool is scanned for spatial-temporal clusters that are consistent with a plausible entity trajectory.
3. Clusters meeting initiation criteria become tentative tracks with initial state estimates derived from the clustered observations.
4. The tentative track then follows the normal lifecycle from tentative towards confirmed or dropped.

This prevents single spurious detections from spawning tracks while still allowing rapid initiation from consistent multi-scan evidence.

### 4.4 Merge and split

**Merge trigger conditions:**
- Two confirmed tracks have state estimates that are statistically indistinguishable (overlapping covariance ellipsoids beyond a threshold).
- Cross-track signature similarity exceeds a threshold.
- Contextual evidence supports merge (e.g., two radar tracks converging to one video detection).

**Merge procedure:**
- The track with the longer or higher-quality evidence history becomes the survivor.
- The other track's evidence chain is linked to the survivor.
- The merge is recorded as an auditable event with rationale.

**Split trigger conditions:**
- A single track produces innovations that are systematically bimodal.
- Multiple distinct detections in the same scan consistently associate to the same track.
- Signature evidence suggests two distinct entities.

**Split procedure:**
- Two new tracks are initiated from the split point.
- The parent track's evidence prior to the split is copied to both successors with appropriate attribution.
- The split is recorded with rationale.

Both merge and split events are first-class entries in the evidence store and must be visible in replay.

---

## 5. Cross-Sensor Correlation

### 5.1 The problem

Different sensors observe different physical quantities. Correlating a radar track (range/azimuth/range-rate) with a video track (bearing/bounding box) requires projecting both into a common space. This is nontrivial because:

- Measurement noise profiles differ by orders of magnitude.
- Sensors have different fields of view and coverage gaps.
- Update rates differ, so tracks from different sensors may not have contemporaneous states.
- Systematic biases (e.g., a miscalibrated radar azimuth) can defeat naive correlation.

### 5.2 Recommended approach

Use a **track-to-track correlation** stage that runs after per-sensor tracking:

1. Each sensor (or sensor cluster) maintains its own local tracks using the UKF pipeline described above.
2. A **correlation engine** periodically evaluates whether local tracks from different sensors refer to the same entity.
3. Correlated local tracks are fused into a **system-level track** that becomes the canonical entity in the world model.

This two-tier architecture (local tracking → system-level fusion) has several advantages:

- Sensor-specific processing is isolated and testable.
- Cross-sensor correlation can use both kinematic and non-kinematic features (e.g., "the radar track and the video track are in the same place AND the video classification is consistent with the radar cross-section").
- Correlation failures are visible as separate local tracks, not as silent state corruption.

### 5.3 Correlation scoring

Cross-sensor correlation should be scored using a weighted combination of:

- **Kinematic consistency**: predicted positions from both local tracks, projected to the same time, should be statistically close (Mahalanobis distance in the common state space).
- **Classification consistency**: if both sensors provide classification hypotheses, these should be compatible.
- **Signature consistency**: if both sensors contribute to the signature store, the embeddings should be similar.
- **Temporal consistency**: the tracks should have overlapping active time windows.

Weights should be tunable per sensor pair and per deployment environment.

---

## 6. Coordinate Frame Management

### 6.1 Common fusion frame

All state estimation should be performed in a consistent local tangent frame. The recommended default is **East-North-Up (ENU)** centered on a site-specific reference point.

The fusion engine must:

- Accept observations in any supported frame (sensor-local, body, ENU, NED, WGS84, ECEF).
- Transform observations into the fusion frame before measurement update.
- Expose the transform chain as inspectable metadata on every observation.
- Detect and flag transform-chain errors (e.g., a sensor reporting positions that are systematically offset after a calibration change).

### 6.2 Transform chain versioning

Transforms are not static. Sensor mounts shift, calibrations are updated, and platforms move. The fusion engine must:

- Query the current transform chain version from the frame-transforms service.
- Associate each state estimate with the transform versions used to produce it.
- Support replay with historical transform chain versions.

---

## 7. Performance and Scalability

### 7.1 Indicative computational budget

The following are starting-point targets that should be refined during Wave 1:

| Metric | Target |
|---|---|
| Observation-to-state-update latency | < 10 ms per observation (single track) |
| Association cycle time (full scan) | < 50 ms for 500 tracks, 2000 observations |
| Maximum concurrent confirmed tracks | 1000 per fusion instance |
| OOSM reprocessing window | 2 seconds |
| Hypothesis tree depth | 5–8 scans |
| Maximum hypothesis count per cluster | 200 |

### 7.2 Scaling strategy

- **Spatial partitioning**: partition the tracking volume into sectors. Each sector runs an independent fusion instance. Cross-sector handoff is managed as a correlation event.
- **Sensor partitioning**: in extreme cases, partition by sensor group rather than by space, with a system-level correlation stage.
- **Load shedding**: if computational budget is exceeded, reduce hypothesis tree depth and increase pruning aggressiveness, with a corresponding reduction in reported confidence.

---

## 8. Integration Points

### 8.1 Upstream (inputs)

The fusion engine consumes `ObservationEnvelope` messages from the observation bus. It does not interact with sensors directly.

### 8.2 Downstream (outputs)

The fusion engine produces:

- **WorldEvent** messages describing track state changes (creation, update, merge, split, drop).
- **WorldSnapshot** on request, representing the full set of active tracks and their current states.

These feed the canonical world model, which in turn feeds the signature service and risk engine.

### 8.3 Configuration dependencies

- Frame-transforms service (for coordinate conversions)
- Calibration store (for sensor noise models)
- Policy configuration (for lifecycle parameters, gating thresholds, pruning limits)

---

## 9. Testability

### 9.1 Unit-level

- Transform round-trip tests (observation → fusion frame → back)
- UKF predict-update consistency tests with known inputs
- Gate threshold tests (ensure true associations pass; distant false associations are rejected)
- IMM model-switching tests with synthetic maneuver data

### 9.2 Scenario-level

- Two-sensor correlation on a straight-line trajectory
- Track continuity through a 90-degree turn
- Merge of converging tracks with compatible signatures
- Split detection when two closely-spaced entities diverge
- Coasting through a 30-second occlusion and reacquisition
- OOSM handling with a delayed radar update
- Initiation suppression of a single spurious detection

### 9.3 Replay-level

- Deterministic replay produces identical track histories given identical inputs and configuration
- Replay with injected sensor dropout produces expected degradation

---

## 10. Rust Implementation Guidance

### 10.1 Trait design

The fusion engine's primary traits (as outlined in document 09) should be expanded:

```rust
pub trait AssociationSolver {
    fn solve(
        &self,
        tracks: &[TrackState],
        observations: &[ObservationEnvelope],
        gate_config: &GateConfig,
    ) -> AssociationResult;
}

pub trait StateEstimator {
    fn predict(&self, state: &TrackState, dt: f64) -> TrackState;
    fn update(&self, state: &TrackState, obs: &ObservationEnvelope) -> TrackState;
}

pub trait ProcessModel {
    fn transition(&self, state: &StateVector, dt: f64) -> StateVector;
    fn process_noise(&self, dt: f64) -> CovarianceMatrix;
}

pub trait MeasurementModel {
    fn predict_measurement(&self, state: &StateVector) -> MeasurementVector;
    fn measurement_noise(&self) -> CovarianceMatrix;
    fn jacobian(&self, state: &StateVector) -> MeasurementJacobian;
}
```

### 10.2 Crate structure within fusion-engine

```text
crates/fusion-engine/
├── src/
│   ├── lib.rs
│   ├── association/
│   │   ├── mod.rs
│   │   ├── gating.rs
│   │   ├── mht.rs
│   │   ├── hypothesis.rs
│   │   └── pruning.rs
│   ├── estimation/
│   │   ├── mod.rs
│   │   ├── ukf.rs
│   │   ├── ekf.rs
│   │   ├── imm.rs
│   │   └── oosm.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── process/
│   │   │   ├── constant_velocity.rs
│   │   │   ├── constant_accel.rs
│   │   │   ├── coordinated_turn.rs
│   │   │   └── stationary.rs
│   │   └── measurement/
│   │       ├── radar.rs
│   │       ├── video.rs
│   │       ├── lidar.rs
│   │       └── telemetry.rs
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── initiation.rs
│   │   ├── state_machine.rs
│   │   ├── merge.rs
│   │   └── split.rs
│   ├── correlation/
│   │   ├── mod.rs
│   │   └── cross_sensor.rs
│   └── config.rs
└── tests/
    ├── association_tests.rs
    ├── estimation_tests.rs
    ├── lifecycle_tests.rs
    ├── correlation_tests.rs
    └── scenarios/
        └── *.json
```

### 10.3 Key design constraints

- All matrix operations should use a Rust linear algebra crate (`nalgebra` is recommended) with compile-time dimensionality where practical.
- The association solver must be deterministic for a given input ordering to support replay.
- The hypothesis tree structure must be serialisable for evidence storage and debugging.
- All configuration (gate thresholds, lifecycle parameters, pruning limits) must be loadable from the config service, not hardcoded.

---

## 11. Open Design Questions

These should be resolved during Wave 1 implementation and recorded as Architecture Decision Records:

1. Should the MHT implementation use track-oriented or hypothesis-oriented tree management?
2. What is the right balance between OOSM reprocessing fidelity and computational cost?
3. Should cross-sensor correlation be synchronous (blocking) or asynchronous (eventually consistent)?
4. How should the spatial partitioning boundaries be defined — static sectors or dynamic clustering?
5. What is the minimum sensor diversity required before a track can be promoted to confirmed?
6. Should the IMM model set be fixed per entity class or dynamically adapted?

---

## 12. Relationship to Other Documents

- **Document 03** (Platform Architecture): this document provides the implementation detail behind the "Fusion and association engine" subsystem.
- **Document 04** (Data Contracts): the `ObservationEnvelope`, `WorldEntity`, and associated types are consumed and produced by this subsystem.
- **Document 05** (Learning Pipeline): the signature service provides evidence used in cross-sensor correlation scoring.
- **Document 06** (Risk Grading): fusion quality (track continuity, confidence, uncertainty bounds) directly affects risk grade confidence.
- **Document 09** (Rust Workspace): the `fusion-engine` crate structure proposed here refines the workspace plan.
