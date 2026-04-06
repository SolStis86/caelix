# 07b. Simulation and Synthetic Testing Strategy

## Purpose

This document defines how the Caelix platform is tested against scenarios that have not yet occurred in production. The original proposal emphasises replay — re-running recorded data through the system — and this is valuable, but it only tests against the past. Replay cannot help with:

- Edge cases that have never happened at a deployment site.
- Adversarial scenarios designed to defeat the platform's sensors or logic.
- Rare but safety-critical events where ground truth is needed but real data does not exist.
- Pre-deployment validation at a new site where no historical data is available.
- Regression testing of fusion, lifecycle, and risk logic against controlled, repeatable inputs.

Simulation fills this gap. It provides a controlled, repeatable, ground-truth-known environment in which every aspect of the platform — from adapter ingestion through to risk grade output — can be exercised and measured.

---

## 1. Simulation Architecture

### 1.1 Design principle

The simulation harness injects synthetic observations into the platform's observation bus. From the perspective of every downstream component (fusion, world model, risk engine, operator API), simulated observations are indistinguishable from real ones. This means:

- The simulation does not require a separate "test mode" in the platform.
- The same code paths that process real data process simulated data.
- Results from simulation runs are directly comparable to results from replay runs.
- The simulation harness is external to the core platform — it is a producer, not a modification.

### 1.2 Architecture diagram

```
┌─────────────────────────────────────────────────────┐
│                 Simulation Harness                   │
│  ┌──────────┐  ┌──────────┐  ┌───────────────────┐  │
│  │ Scenario │  │ Sensor   │  │ Ground Truth      │  │
│  │ Engine   │  │ Simulators│  │ Recorder          │  │
│  └────┬─────┘  └────┬─────┘  └────────┬──────────┘  │
│       │              │                 │              │
│       └──────┬───────┘                 │              │
│              │                         │              │
│              ▼                         ▼              │
│     ObservationEnvelopes        GroundTruthLog       │
└──────────────┬─────────────────────────┬─────────────┘
               │                         │
               ▼                         │
┌──────────────────────────┐             │
│   Observation Bus        │             │
│   (standard platform)    │             │
└──────────┬───────────────┘             │
           ▼                             │
┌──────────────────────────┐             │
│   Fusion → World Model   │             │
│   → Risk Engine          │             │
│   (standard platform)    │             │
└──────────┬───────────────┘             │
           ▼                             ▼
┌──────────────────────────────────────────────┐
│              Evaluation Engine                │
│  Compares platform outputs against           │
│  ground truth to produce scored results      │
└──────────────────────────────────────────────┘
```

### 1.3 Key components

**Scenario engine**: defines what happens in the simulated world — entity trajectories, behaviours, appearances, zone interactions, and environmental conditions.

**Sensor simulators**: convert scenario-level entity states into sensor-specific observations with realistic noise, latency, detection probability, and failure characteristics.

**Ground truth recorder**: captures the true state of every simulated entity at every time step. This is what the platform's outputs are evaluated against.

**Evaluation engine**: compares platform outputs (tracks, entity states, identity beliefs, risk grades) against ground truth and produces quantitative scores.

---

## 2. Scenario Definition

### 2.1 Scenario format

Scenarios are defined in a declarative format that specifies:

```rust
pub struct SimScenario {
    pub scenario_id: String,
    pub name: String,
    pub description: String,
    pub duration_s: f64,
    pub environment: SimEnvironment,
    pub entities: Vec<SimEntity>,
    pub events: Vec<SimEvent>,
    pub sensor_config: Vec<SimSensorConfig>,
    pub evaluation_criteria: Vec<EvaluationCriterion>,
}

pub struct SimEnvironment {
    pub site_geometry: SiteGeometry,       // zones, corridors, boundaries
    pub weather: WeatherProfile,           // affects sensor performance
    pub time_of_day: TimeProfile,          // affects visual sensors
    pub electromagnetic: Option<EMProfile>, // GPS quality, interference
}

pub struct SimEntity {
    pub entity_id: String,
    pub entity_class: String,
    pub trajectory: Trajectory,            // position over time
    pub appearance: AppearanceProfile,     // visual, thermal, radar signatures
    pub telemetry: Option<TelemetryProfile>, // cooperative ID behaviour
    pub behaviour_tags: Vec<String>,       // "loitering", "route_following", etc.
}
```

### 2.2 Trajectory specification

Entity trajectories can be specified as:

- **Waypoint sequences**: a series of (position, time, speed) tuples with interpolation between them. Suitable for simple linear or piecewise-linear paths.
- **Route-following**: a reference to a predefined route (road, shipping lane, airway) with speed and deviation parameters. Suitable for testing corridor adherence logic.
- **Behaviour-driven**: a set of behavioural rules (e.g., "approach zone X, loiter for 120 seconds, then depart on heading 270"). Suitable for testing risk factor detection.
- **Stochastic**: a base trajectory with noise parameters applied to position, speed, and heading at each time step. Suitable for testing fusion robustness.

### 2.3 Scenario events

Scenarios can include timed events that alter the simulation state:

| Event type | Description | Example |
|---|---|---|
| `SensorFailure` | A sensor goes offline or degrades | Radar-02 fails at t=300s |
| `SensorRecovery` | A sensor comes back online | Radar-02 recovers at t=450s |
| `EntitySpawn` | A new entity appears in the scenario | Drone spawns at t=120s at position X |
| `EntityDespawn` | An entity leaves the scenario | Vessel departs at t=600s |
| `WeatherChange` | Weather conditions change | Fog onset at t=200s, visibility drops to 200m |
| `GPSDegradation` | GPS quality degrades or is denied | GPS denied in zone X from t=100s to t=300s |
| `TelemetrySpoofing` | An entity begins transmitting false telemetry | Entity E3 reports false position from t=150s |
| `ZoneActivation` | A zone changes status | Restricted zone activated at t=0s |
| `PolicyChange` | Risk policy version changes mid-scenario | Policy v1.4 replaced by v1.5 at t=400s |

---

## 3. Sensor Simulation

### 3.1 Purpose

The sensor simulator translates ground-truth entity states into realistic sensor observations. This is critical because the platform never sees ground truth directly — it only sees noisy, incomplete, delayed sensor reports.

### 3.2 Simulation parameters per sensor type

**Radar simulator**

| Parameter | Description | Typical range |
|---|---|---|
| Detection probability | P(detect) as a function of range and RCS | 0.7–0.99 |
| Range noise σ | Standard deviation of range measurement | 5–50m |
| Azimuth noise σ | Standard deviation of azimuth measurement | 0.1–2.0° |
| Elevation noise σ | Standard deviation of elevation measurement | 0.5–5.0° |
| Range-rate noise σ | Standard deviation of Doppler measurement | 0.1–2.0 m/s |
| Update rate | Scan rate | 1–10 Hz |
| False alarm rate | Spurious detections per scan | 0–5 per scan |
| Clutter model | Background clutter density and distribution | Site-specific |

**EO/IR video simulator**

| Parameter | Description | Typical range |
|---|---|---|
| Detection probability | P(detect) as function of range, size, contrast | 0.5–0.95 |
| Bounding box noise σ | Pixel-level noise on detection box | 2–20 px |
| Bearing noise σ | Derived from bbox centre and camera model | 0.1–1.0° |
| Classification accuracy | P(correct class) | 0.6–0.95 |
| Misclassification matrix | Confusion between classes | Per entity class |
| Frame rate | Detection output rate | 5–30 Hz |
| Field of view | Camera coverage cone | Per camera placement |
| Occlusion model | Whether the camera can see the entity given geometry | Binary per frame |
| Lighting sensitivity | Detection degradation in low light | Time-of-day dependent |

**LiDAR simulator**

| Parameter | Description | Typical range |
|---|---|---|
| Detection probability | P(detect) as function of range | 0.8–0.99 |
| Position noise σ | 3D position noise | 0.05–0.5m |
| Extent noise σ | Size measurement noise | 0.1–1.0m |
| Update rate | Scan rate | 5–20 Hz |
| Range limit | Maximum detection range | 50–300m |

**ADS-B / AIS simulator**

| Parameter | Description | Typical range |
|---|---|---|
| Report rate | Transmission frequency | 0.5–2 Hz |
| Position accuracy | Reported position noise | 5–50m (honest); 0–5000m (spoofed) |
| Spoofing mode | Whether the entity is transmitting truthful data | Boolean + offset model |
| Dropout probability | P(missed transmission) | 0.01–0.10 |

### 3.3 Correlated sensor behaviour

The sensor simulator must model correlations between sensors:

- An entity occluded from one camera may still be visible to another.
- An entity in a radar shadow may still be visible to a camera.
- GPS degradation affects ADS-B/AIS accuracy but not radar or camera.
- Weather affects cameras and LiDAR differently from radar.

These correlations are driven by the scenario's environment model, not configured independently per sensor.

---

## 4. Ground Truth

### 4.1 Ground truth log format

The ground truth log records the true state of every entity at a configurable time resolution (default: 10 Hz):

```rust
pub struct GroundTruthFrame {
    pub timestamp_utc: i64,
    pub entities: Vec<GroundTruthEntity>,
}

pub struct GroundTruthEntity {
    pub entity_id: String,               // scenario-assigned ID
    pub position: [f64; 3],              // true position (ENU)
    pub velocity: [f64; 3],              // true velocity
    pub heading_deg: f64,                // true heading
    pub entity_class: String,            // true class
    pub identity_label: String,          // true identity
    pub is_visible_to: Vec<String>,      // which sensors can see this entity
    pub is_in_zone: Vec<String>,         // which zones the entity is inside
    pub behaviour_state: String,         // current behaviour tag
    pub telemetry_honest: bool,          // is telemetry truthful
}
```

### 4.2 Ground truth is never available to the platform

The ground truth log is consumed only by the evaluation engine, never by the platform under test. The platform receives only the simulated sensor observations. This ensures the test is valid.

---

## 5. Evaluation Engine

### 5.1 Purpose

The evaluation engine compares platform outputs against ground truth to produce quantitative, reproducible performance metrics.

### 5.2 Track-level metrics

| Metric | Definition | Target |
|---|---|---|
| Track completeness | Fraction of ground-truth entity lifetime covered by a platform track | > 0.90 |
| Track purity | Fraction of observations in a track that belong to the same ground-truth entity | > 0.95 |
| Track fragmentation | Number of platform tracks per ground-truth entity (1.0 = perfect) | < 1.5 |
| False track rate | Number of platform tracks with no corresponding ground-truth entity | < 0.05 per scenario |
| Track initiation delay | Time from first ground-truth visibility to confirmed track | < 5s |
| Track drop delay | Time from last ground-truth visibility to track drop | Within lifecycle thresholds |

### 5.3 Position accuracy metrics

| Metric | Definition | Target |
|---|---|---|
| RMS position error | Root mean square of 3D position error across all active tracks | < 10m (radar+video); < 2m (LiDAR) |
| Position error p95 | 95th percentile of position error | < 25m |
| Velocity error RMS | Root mean square of velocity error | < 2 m/s |

### 5.4 Identity metrics

| Metric | Definition | Target |
|---|---|---|
| Correct ID rate | Fraction of confirmed entities with correct best-label | > 0.85 |
| ID stabilisation time | Time from confirmed track to stable correct identity | < 60s |
| False merge rate | Fraction of merges where the merged entities were actually distinct | < 0.05 |
| False split rate | Fraction of splits where the split entity was actually a single object | < 0.05 |
| Re-identification success | Fraction of entity reappearances correctly linked to the dormant entity | > 0.80 |

### 5.5 Risk grading metrics

| Metric | Definition | Target |
|---|---|---|
| Grade accuracy | Fraction of entities whose grade matches the scenario-defined expected grade | > 0.90 |
| Grade latency | Time from behaviour onset to correct grade change | < 30s |
| False elevation rate | Fraction of entities graded Elevated+ that should have been Low/Guarded | < 0.10 |
| Missed elevation rate | Fraction of entities that should have been Elevated+ but were graded Low/Guarded | < 0.05 |
| Explanation correctness | Fraction of explanations that cite the correct primary factor | > 0.90 |

### 5.6 Evaluation report format

Each simulation run produces an evaluation report:

```text
scenario-eval-2026-07-15T10-30-00Z/
├── summary.json              # Overall pass/fail and aggregate metrics
├── track_metrics.json        # Per-entity track metrics
├── position_metrics.json     # Position accuracy over time
├── identity_metrics.json     # Identity correctness and timing
├── risk_metrics.json         # Risk grade accuracy and latency
├── timeline.jsonl            # Time-series of all metric values
├── failures/                 # Detailed records of specific failures
│   ├── false_merge_001.json
│   ├── missed_elevation_001.json
│   └── ...
└── config/                   # Scenario and platform config used
    ├── scenario.json
    └── platform_config.json
```

---

## 6. Scenario Library

### 6.1 Canonical test scenarios

The platform should maintain a growing library of canonical scenarios. The following are the initial set, designed to cover the most critical capabilities and the most dangerous failure modes.

**S-01: Baseline straight-line transit**
A single entity transits the monitored area on a straight path at constant speed, visible to radar and camera. All sensors nominal.
Tests: basic track initiation, continuity, and position accuracy.

**S-02: Multi-entity crossing paths**
Three entities cross paths at the centre of the monitored area at similar speeds. Tests: association correctness under ambiguity, false merge avoidance.

**S-03: Sensor handoff**
An entity moves from the coverage of Sensor Group A to Sensor Group B with a 10-second overlap zone. Tests: track continuity across sensor handoff, cross-sensor correlation.

**S-04: Occlusion and reacquisition**
An entity passes behind a structure (camera-occluded for 30 seconds, radar-occluded for 15 seconds). Tests: occlusion state handling, coasting accuracy, reacquisition linking.

**S-05: Coordinated multi-entity incursion**
Five entities approach a restricted zone from different directions within a 60-second window. Tests: capacity under burst load, alert queue management, grade accuracy under simultaneous threats.

**S-06: GPS spoofing**
An entity transmits ADS-B with a false position offset by 500m from its true location while visible to radar and camera. Tests: telemetry trust handling, cross-modal conflict detection, identity mismatch scoring.

**S-07: Loitering behaviour**
An entity enters the monitored area, slows, and loiters near a sensitive zone for 10 minutes before departing. Tests: behavioural risk factor detection, grade escalation timing, hysteresis on departure.

**S-08: Sensor degradation cascade**
Cameras degrade due to fog onset, followed by radar dropout 5 minutes later, followed by camera recovery. Tests: graceful degradation, confidence penalty propagation, recovery behaviour.

**S-09: Split scenario**
Two closely-spaced entities are initially tracked as one, then diverge. Tests: split detection, evidence chain partitioning, successor entity initialisation.

**S-10: Novel entity type**
An entity with no prior signature or matching classification appears. Tests: cold-start behaviour, unresolved identity handling, risk grading under identity uncertainty.

**S-11: High clutter environment**
A scenario with heavy false alarm rates (radar clutter, camera false detections) alongside real entities. Tests: false track suppression, track purity under noise.

**S-12: Long-duration endurance**
An 8-hour scenario with steady-state traffic, periodic bursts, and gradual environmental change. Tests: memory stability, latency drift, evidence store growth.

**S-13: Cross-site transit (federated)**
An entity departs Site A and arrives at Site B 2 hours later. Requires federated simulation with two site instances. Tests: cross-site correlation, departure/arrival matching, global entity registry.

**S-14: Adversarial manoeuvring**
An entity performs erratic speed and heading changes designed to fragment tracking (sharp turns, sudden stops, rapid acceleration). Tests: IMM model switching, track maintenance under manoeuvre, MHT hypothesis management.

**S-15: Policy change mid-scenario**
A risk policy update is applied during active monitoring. Tests: policy version transition, grade re-evaluation, explanation version consistency.

### 6.2 Scenario composition

Complex scenarios can be composed from simpler building blocks. A composition engine should support:

- Importing entity trajectories from one scenario into another.
- Overlaying environmental conditions onto existing scenarios.
- Combining sensor configurations from different scenario fragments.
- Parameterising scenarios (e.g., "run S-04 with occlusion durations of 10s, 30s, 60s, and 120s").

### 6.3 Scenario versioning

Scenarios are versioned alongside the platform code. A scenario that passes on platform version N must be retested when the platform is updated to version N+1. Regression failures are treated as release blockers.

---

## 7. Synthetic Data Generation

### 7.1 Beyond scripted scenarios

Scripted scenarios cover known edge cases, but the space of possible situations is vast. Synthetic data generation uses procedural and stochastic methods to explore the scenario space more broadly.

**Random entity injection**: generate entities with random trajectories (constrained to physically plausible kinematics) and random sensor visibility patterns. Useful for stress-testing fusion at scale.

**Mutation-based testing**: take an existing scenario and mutate it — change an entity's speed by 20%, shift a trajectory by 50m, add an extra entity, degrade a sensor earlier. Useful for finding boundary conditions near known scenarios.

**Adversarial generation**: use optimisation to find scenarios that maximise a specific failure metric (e.g., false merge rate). Start with a random scenario and iteratively adjust entity trajectories to produce the worst-case outcome. Useful for finding scenarios that defeat the current platform configuration.

### 7.2 Volume

The simulation harness should support:

| Run type | Duration | Frequency |
|---|---|---|
| Single canonical scenario | 5–60 minutes | Every CI build |
| Full canonical suite (S-01 through S-15) | 2–4 hours | Every release candidate |
| Stochastic batch (100 random scenarios) | 8–24 hours | Weekly |
| Adversarial search | 24–72 hours | Per delivery wave |

---

## 8. Integration with CI/CD

### 8.1 Simulation as a gate

Selected simulation scenarios serve as release gates:

| Gate | Scenarios | Pass criteria |
|---|---|---|
| PR merge gate | S-01, S-02 (fast, basic) | All metrics within targets |
| Release candidate gate | S-01 through S-12 | All metrics within targets; no regressions from previous release |
| Deployment gate | Full suite including site-specific scenarios | All metrics within targets; site-specific pass criteria met |

### 8.2 Regression detection

The evaluation engine stores results from every run. A regression is detected when:

- Any metric degrades by more than a configurable margin (default: 5% relative) compared to the previous release baseline.
- Any scenario that previously passed now fails.
- Any new failure mode appears in the `failures/` directory that was not present in the baseline.

Regressions block the release and generate a detailed diff report showing which metrics degraded, on which scenarios, and which platform component changed since the baseline.

### 8.3 Benchmark tracking

Long-term metric trends are tracked and visualised:

- Track completeness over time (are we getting better at maintaining tracks?).
- Identity stabilisation time over time (are we recognising entities faster?).
- False merge rate over time (is association getting more accurate?).
- Grade accuracy over time (is risk grading improving?).

These trends feed the delivery wave exit criteria and the learning pipeline's effectiveness metrics.

---

## 9. Simulation Harness Implementation

### 9.1 Rust crate

The simulation harness is a new crate in the workspace:

```text
crates/sim-harness/
├── src/
│   ├── lib.rs
│   ├── scenario/
│   │   ├── mod.rs
│   │   ├── loader.rs          # Scenario file parsing
│   │   ├── engine.rs          # Scenario execution loop
│   │   ├── trajectory.rs      # Trajectory interpolation and generation
│   │   └── events.rs          # Timed event dispatch
│   ├── sensors/
│   │   ├── mod.rs
│   │   ├── radar.rs           # Radar observation simulator
│   │   ├── video.rs           # EO/IR observation simulator
│   │   ├── lidar.rs           # LiDAR observation simulator
│   │   ├── telemetry.rs       # ADS-B/AIS simulator
│   │   └── noise.rs           # Noise models and sampling
│   ├── ground_truth/
│   │   ├── mod.rs
│   │   └── recorder.rs        # Ground truth log writer
│   ├── evaluation/
│   │   ├── mod.rs
│   │   ├── track_eval.rs      # Track-level metrics
│   │   ├── position_eval.rs   # Position accuracy metrics
│   │   ├── identity_eval.rs   # Identity metrics
│   │   ├── risk_eval.rs       # Risk grade metrics
│   │   └── report.rs          # Report generation
│   └── config.rs
├── scenarios/
│   ├── s01_baseline_transit.json
│   ├── s02_crossing_paths.json
│   ├── ...
│   └── s15_policy_change.json
└── tests/
    ├── scenario_parse_tests.rs
    ├── sensor_noise_tests.rs
    └── evaluation_tests.rs
```

### 9.2 Execution modes

The simulation harness supports three execution modes:

**Embedded**: the harness runs in-process alongside the platform, injecting observations directly into the fusion engine's input queue. Fastest, suitable for CI.

**Bus-connected**: the harness publishes observations to the observation bus, and the platform consumes them normally. Tests the full transport path. Suitable for integration testing.

**Recorded**: the harness generates a recording of all observations and ground truth, which can be replayed later. Suitable for sharing scenarios across teams or environments.

### 9.3 Determinism

Simulation runs must be deterministic: the same scenario with the same random seed produces identical observations and identical ground truth. This is critical for regression testing — a failing test must be reproducible.

The sensor simulators use seeded pseudo-random number generators. The seed is recorded in the evaluation report. Rerunning with the same seed reproduces the run exactly.

---

## 10. Relationship to Replay

Simulation and replay are complementary:

| Aspect | Replay | Simulation |
|---|---|---|
| Data source | Recorded real observations | Synthetic observations from scenario |
| Ground truth | Unknown (unless manually annotated) | Known by construction |
| Scenario coverage | Limited to what has happened | Unlimited; can explore hypotheticals |
| Realism | High (it's real data) | Depends on sensor model quality |
| Determinism | Deterministic (fixed input) | Deterministic (given seed) |
| Use for regression | Yes (does the platform still handle this real case?) | Yes (does the platform still handle this controlled case?) |
| Use for accreditation | Strong (demonstrates real-world performance) | Supporting (demonstrates robustness) |

Both should be used. Replay validates real-world performance. Simulation validates robustness and explores the unknown.

---

## 11. Accreditation Support

### 11.1 Evidence packages

For accreditation reviews, the simulation harness produces evidence packages containing:

- Scenario definitions with rationale (why this scenario tests a safety-relevant capability).
- Sensor simulation parameters with justification (why these noise levels are representative).
- Ground truth logs.
- Platform outputs.
- Evaluation reports with pass/fail determination.
- Metric trend data showing improvement over delivery waves.
- Regression test history showing no unresolved regressions.

### 11.2 Scenario traceability

Each canonical scenario should be traceable to:

- A specific platform requirement or safety claim.
- A threat model entry (from document 02).
- A risk factor category (from document 06).

This traceability matrix demonstrates that the simulation suite covers the platform's safety-relevant capabilities systematically, not ad hoc.

---

## 12. Open Design Questions

To be resolved during Wave 1–2 and recorded as ADRs:

1. What scenario definition format should be used — JSON, YAML, a custom DSL, or Rust builder APIs?
2. Should sensor simulators be calibrated against real sensor data from deployment sites, and if so, how is this calibration managed?
3. What is the acceptable fidelity/speed tradeoff for CI scenarios versus nightly scenarios?
4. Should the adversarial scenario generator use gradient-based optimisation, evolutionary methods, or random search?
5. How should federated simulation be orchestrated — a single harness simulating multiple sites, or multiple harness instances coordinated by a test runner?
6. Should the scenario library be open (available to all platform developers) or controlled (to prevent overfitting to test cases)?

---

## 13. Relationship to Other Documents

- **Document 03b** (Fusion Deep-Dive): fusion algorithm parameters (gating, MHT, UKF) are directly testable via simulation. Scenarios S-02, S-03, S-04, S-09, and S-14 specifically target fusion edge cases.
- **Document 03c** (Latency Budgets): the benchmark scenarios in document 03c should be implemented as simulation scenarios for repeatable performance testing.
- **Document 04b** (Entity Lifecycle): lifecycle transitions (occlusion, dormancy, merge, split, reacquisition) are exercised by scenarios S-04, S-05, S-09, and S-13.
- **Document 06** (Risk Grading): risk grade accuracy is a first-class evaluation metric. Scenarios S-05, S-06, S-07, and S-15 specifically target risk grading logic.
- **Document 06b** (Operator Experience): operator workflow simulation (how alerts queue, how triage works under load) can be driven by the multi-entity scenarios S-05 and S-12.
- **Document 07** (Delivery Plan): simulation gates should be integrated into the wave exit criteria. The canonical scenario suite should be complete by end of Wave 2.
- **Document 08** (Infrastructure): simulation runs are a CI/CD workload with specific compute requirements (parallel scenario execution, evaluation storage).
