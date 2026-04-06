# Processing Flow

## End-to-end path

### 1. Observation ingress
- receive `ObservationEnvelope`
- validate schema and version
- verify timestamps and field coherence
- resolve sensor and site configuration
- attach or resolve trust-related policy inputs

### 2. Frame resolution
- fetch transform chain metadata
- transform to ENU
- annotate observation with transform lineage
- flag transformation anomalies if detected

### 3. Sector routing
- determine static sector membership
- enqueue observation for the appropriate local tracker

### 4. Local tracking pipeline
For the local tracker owning the observation:

1. select active candidate tracks
2. predict candidate states to observation time
3. perform covariance-scaled gating
4. build and score track-oriented MHT hypotheses
5. prune and collapse hypotheses as configured
6. update UKF state estimates
7. update IMM model probabilities
8. apply lifecycle transition logic
9. emit local-track diagnostics and evidence entries

### 5. OOSM path
If the observation is late:
- if inside replay window, retroactively insert and re-propagate
- else if eligible, apply approximate late-update path
- else log as late evidence without state mutation

### 6. Local track publication
- publish/update local track state
- include confidence summary, trust-influenced quality, and lifecycle state

### 7. Cross-sensor correlation
At configured cadence:
- gather active local tracks in the sector
- align them to a common comparison time
- compute correlation scores
- update or create canonical system tracks
- emit system-level lifecycle events

### 8. Downstream publication
- emit `WorldEvent`
- refresh canonical `WorldSnapshot`
- persist replay/evidence artifacts

## Sequence sketch

```text
ObservationEnvelope
    -> validation
    -> transform resolution
    -> ENU normalization
    -> sector routing
    -> local association (MHT)
    -> state update (UKF / IMM)
    -> lifecycle application
    -> local track output
    -> async correlation
    -> canonical track update
    -> WorldEvent / WorldSnapshot
```

## Important branching behavior

### Sparse packet path
Observations missing optional fields should still progress if the modality payload is valid enough for the relevant measurement model.

### Trusted fast-confirm path
A highly trusted observation stream may shorten the confirmation path if policy allows.

### Review-gated path
Certain transitions should emit review requests instead of silently auto-committing.

### Load-shed path
When computational pressure rises, pruning parameters may adapt. The system must log that policy shift.
