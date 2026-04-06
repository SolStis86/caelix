# Testing and Validation Plan

## Testing philosophy

This subsystem needs more than unit correctness. It needs:

- deterministic behavior
- statistical sanity
- scenario realism
- replay confidence
- operational explainability

## 1. Unit tests

### Association
- gate inclusion / exclusion behavior
- deterministic tie-breaking
- pruning rules
- N-scan-back collapse behavior

### Estimation
- UKF predict/update consistency
- IMM model switching on synthetic maneuvers
- covariance sanity checks
- ballistic model behavior for aerial munitions

### Contracts and transforms
- schema validation
- sparse packet acceptance
- transform round-trip behavior
- transform version capture

### Policy
- trust-score influence on confirmation
- review gate triggering
- OOSM mode selection
- occlusion evidence assessment

## 2. Scenario tests

### Recommended MVP scenarios
- radar-only aircraft initiation
- radar + EO/IR drone tracking
- ADS-B + radar aircraft confirmation
- drone temporary loss in camera blind zone
- low-trust telemetry near trusted radar track
- short OOSM radar delay within replay window
- very late telemetry update logged but not applied
- merge event requiring operator review
- split event from persistent bimodal innovations
- munition track with rapid maneuver profile

## 3. Replay tests

- identical input + identical config => identical track history
- historical transform versions reproduce prior result paths
- trust-score degradation changes timing in explainable ways
- load shedding changes are visible and reproducible

## 4. Validation data strategy

Use a staged validation approach:

1. synthetic trajectories with known truth
2. modality-isolated sensor simulations
3. mixed-modality replay packs
4. client/site calibration datasets when available

## 5. Observability requirements

The implementation should expose:

- per-stage latency
- gate pass rate
- hypothesis count pressure
- correlation score distributions
- review event counts
- OOSM mode usage
- track lifecycle transition counts
