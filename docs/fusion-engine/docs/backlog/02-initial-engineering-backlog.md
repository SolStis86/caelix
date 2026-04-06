# Initial Engineering Backlog

## Foundations
- Define `ObservationEnvelope` schema and validation rules
- Define `WorldEvent` and `WorldSnapshot` schemas
- Implement config loader and snapshot model
- Implement deterministic ordering utility
- Create transform lineage reference types

## Local tracking core
- Implement `TrackState` domain model
- Implement covariance-scaled ellipsoidal gating
- Implement track-oriented hypothesis tree model
- Implement pruning policies
- Implement UKF scaffold
- Implement IMM scaffold
- Implement lifecycle state machine

## Sensor models
- Implement radar measurement model
- Implement EO/IR measurement model
- Implement telemetry measurement model
- Implement per-sensor noise model loading
- Implement sparse payload helpers

## Policy layer
- Implement trust policy interfaces
- Implement confirmation score calculator
- Implement occlusion provider interface
- Implement operator review policy
- Implement OOSM policy selection

## Correlation
- Implement local track publication types
- Implement kinematic correlation scorer
- Implement class compatibility scorer
- Implement trust-weighted aggregate scorer
- Implement async correlation scheduler
- Implement canonical track model

## Replay and diagnostics
- Implement hypothesis tree serialization
- Implement replay event log
- Implement latency metrics
- Implement pruning pressure metrics
- Implement lifecycle transition metrics

## Test harness
- Build synthetic trajectory fixtures
- Build radar-only scenario pack
- Build radar + EO/IR scenario pack
- Build radar + telemetry scenario pack
- Build OOSM scenario pack
- Build review-gate scenario pack
