# Configuration Model

## Configuration philosophy

The configuration model should expose policy and deployment tuning without requiring algorithmic rewrites.

## Configuration domains

### 1. Site configuration
- site ID
- ENU reference origin
- sector definitions
- local environment metadata

### 2. Sensor configuration
- sensor ID
- modality
- transform references
- baseline trust score
- calibration bundle version
- supported measurement fields

### 3. Measurement and noise configuration
- noise parameters
- dynamic noise overrides
- quality downgrade rules
- stale-data thresholds

### 4. Association configuration
- gate probability
- gate thresholds by modality
- hypothesis depth
- hypothesis cap
- probability-ratio pruning threshold
- N-scan-back pruning setting

### 5. Lifecycle configuration
- confirmation thresholds by class
- coasting timeout
- occlusion timeout
- dormant timeout
- drop timeout
- trusted-source fast-confirm thresholds

### 6. Correlation configuration
- sensor-pair scoring weights
- async correlation cadence
- canonical track merge thresholds
- review gates for cross-sensor correlation

### 7. OOSM configuration
- replay window
- approximate update thresholds
- late-drop cutoff

### 8. Operator workflow configuration
- review mode by event class
- severity thresholds
- escalation behavior

## Suggested top-level schema sketch

```yaml
site:
  id: "site-01"
  fusionFrame:
    kind: "ENU"
    origin:
      lat: 51.5000
      lon: -0.1200
      altM: 30.0

sectors:
  - id: "north"
    bounds: { ... }

sensors:
  - id: "radar-alpha"
    modality: "radar"
    baselineTrustScore: 0.96
    calibrationBundleVersion: "2026.04.1"

association:
  hypothesisDepth: 5
  hypothesisCapPerCluster: 80
  gateProbability: 0.9999

lifecycle:
  aircraft:
    confirm:
      minScore: 0.82
      nOfM: { n: 3, m: 5, withinSeconds: 8 }
      trustedFastConfirmScore: 0.95

oosm:
  replayWindowMs: 2000
  allowApproximateLateUpdate: true

operatorReview:
  merge: "flag"
  split: "mandatory"
  reacquisition: "flag"
```

## Configuration handling requirements

- all config should be externally loadable
- config must be snapshot-able for replay
- config should support per-site and per-class overrides
- config changes should be versioned and auditable
- runtime changes should be controlled and visible
