# Rust Module Plan

## Recommended crate layout

```text
crates/fusion-engine/
├── src/
│   ├── lib.rs
│   ├── contracts/
│   │   ├── observation.rs
│   │   ├── world_event.rs
│   │   └── world_snapshot.rs
│   ├── ingress/
│   │   ├── validation.rs
│   │   └── routing.rs
│   ├── association/
│   │   ├── gating.rs
│   │   ├── mht.rs
│   │   ├── hypothesis.rs
│   │   ├── clustering.rs
│   │   └── pruning.rs
│   ├── estimation/
│   │   ├── ukf.rs
│   │   ├── imm.rs
│   │   ├── oosm.rs
│   │   └── covariance.rs
│   ├── models/
│   │   ├── process/
│   │   │   ├── constant_velocity.rs
│   │   │   ├── constant_acceleration.rs
│   │   │   ├── coordinated_turn.rs
│   │   │   └── ballistic.rs
│   │   └── measurement/
│   │       ├── radar.rs
│   │       ├── eoir.rs
│   │       └── telemetry.rs
│   ├── lifecycle/
│   │   ├── initiation.rs
│   │   ├── confirmation.rs
│   │   ├── state_machine.rs
│   │   ├── merge.rs
│   │   ├── split.rs
│   │   └── reacquisition.rs
│   ├── correlation/
│   │   ├── local_tracks.rs
│   │   ├── scorer.rs
│   │   ├── async_mode.rs
│   │   └── canonical_tracks.rs
│   ├── policy/
│   │   ├── trust.rs
│   │   ├── occlusion.rs
│   │   ├── review.rs
│   │   └── thresholds.rs
│   ├── frames/
│   │   ├── transform.rs
│   │   └── enu.rs
│   ├── config/
│   │   ├── schema.rs
│   │   └── loader.rs
│   ├── replay/
│   │   ├── event_log.rs
│   │   └── deterministic.rs
│   └── diagnostics/
│       ├── metrics.rs
│       └── traces.rs
└── tests/
```

## Responsibility notes

### contracts/
Defines stable ingress and egress data shapes.

### ingress/
Performs validation, version checks, and sector routing.

### association/
Contains gating and hypothesis management.

### estimation/
Contains UKF, IMM, covariance handling, and OOSM behavior.

### models/
Contains process and measurement models.

### lifecycle/
Owns transitions and evidence-rich lifecycle events.

### correlation/
Owns local-track to canonical-track reconciliation.

### policy/
Owns deployment-specific logic that should not be embedded directly in association or estimation code.

### frames/
Owns coordinate conversions and transform lineage.

### replay/
Owns deterministic playback and event/hypothesis persistence.

### diagnostics/
Owns metrics, anomaly traces, and review/debug support.

## Suggested key traits

```rust
pub trait AssociationSolver {
    fn solve(
        &self,
        tracks: &[TrackState],
        observations: &[ObservationEnvelope],
        ctx: &AssociationContext,
    ) -> AssociationResult;
}

pub trait StateEstimator {
    fn predict(&self, state: &TrackState, dt_s: f64) -> TrackState;
    fn update(&self, state: &TrackState, obs: &ObservationEnvelope) -> TrackState;
}

pub trait MeasurementModel {
    fn supports(&self, obs: &ObservationEnvelope) -> bool;
    fn predict_measurement(&self, state: &StateVector) -> MeasurementVector;
    fn innovation(&self, state: &TrackState, obs: &ObservationEnvelope) -> Innovation;
}

pub trait OcclusionEvidenceProvider {
    fn assess(&self, track: &TrackState, ctx: &FusionContext) -> OcclusionAssessment;
}

pub trait CorrelationMode {
    fn correlate(&self, tracks: &[LocalTrack], ctx: &CorrelationContext) -> CorrelationResult;
}
```
