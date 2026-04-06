# System Architecture

## Architectural style

The engine should be implemented as a **two-tier fusion architecture**:

1. **Local tracking tier**
   - each sensor or sensor cluster maintains local tracks
   - modality-specific measurement models and noise behavior live here
   - updates are measurement-driven and asynchronous

2. **System correlation tier**
   - local tracks from different sensor sources are correlated
   - correlated local tracks are fused into canonical system tracks
   - canonical tracks are published to downstream consumers

This architecture isolates modality complexity while preserving a clean place to perform cross-sensor identity decisions.

## High-level components

### 1. Ingress and normalization
Consumes `ObservationEnvelope` messages from the observation bus, validates them, resolves transform dependencies, and routes them to the correct local tracker and sector.

### 2. Frame transformation
Transforms incoming observations into the fusion frame (ENU), annotates transform lineage, and preserves versioning for replay.

### 3. Local tracking engines
Runs per-modality or per-sensor tracking pipelines using:

- gating
- track-oriented MHT
- UKF prediction / update
- IMM model selection
- lifecycle transitions
- evidence logging

### 4. Cross-sensor correlation engine
Correlates local tracks across radar, EO/IR, and ADS-B / telemetry. Produces or updates system-level canonical tracks.

### 5. Policy layer
Applies configurable behavior for:

- trust scoring
- confirmation thresholds
- gating bounds
- pruning aggressiveness
- OOSM policy
- occlusion handling
- operator review rules

### 6. Replay and audit layer
Ensures deterministic replay, serialisable hypothesis trees, and inspectable event lineage.

### 7. Downstream publication
Produces:

- `WorldEvent`
- `WorldSnapshot`

## Recommended runtime picture

```text
Observation Bus
    |
    v
[ Ingress / Validation ]
    |
    v
[ Frame + Calibration Resolution ]
    |
    v
[ Sector Router ]
    |
    +--> [ Radar Local Tracker ] ----+
    |                                |
    +--> [ EO/IR Local Tracker ] ----+--> [ Cross-Sensor Correlation ] --> [ Canonical System Tracks ]
    |                                |
    +--> [ ADS-B Local Tracker ] ----+
                                         |
                                         +--> WorldEvent
                                         +--> WorldSnapshot
                                         +--> Replay / Evidence Store
```

## Why this shape is preferred

This design is preferred because it:

- matches the deep-dive recommendation for track-to-track correlation
- isolates sensor-specific measurement and quality behavior
- makes correlation failures visible rather than silently corrupting canonical state
- allows policy variation by site and deployment
- supports future signature-aware correlation without destabilizing local tracking

## Key architectural invariants

The implementation should preserve these invariants:

1. Every observation is processed with explicit time semantics.
2. Every state estimate is associated with transform lineage.
3. Every hard lifecycle event is auditable.
4. Deterministic replay must reproduce equivalent track history from identical inputs and configuration.
5. Policy values are loaded from configuration, not hardcoded into algorithms.
6. System-level identity decisions must remain inspectable.
