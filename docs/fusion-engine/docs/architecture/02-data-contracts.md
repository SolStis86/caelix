# Data Contracts

## Contract philosophy

The upstream observation contract must be:

- stable
- sparse
- extensible
- modality-aware
- replay-safe

The downstream publication contracts must be:

- explicit about lifecycle changes
- friendly to downstream consumers
- capable of carrying rationale and confidence

## ObservationEnvelope

`ObservationEnvelope` is the stable ingress contract. It must carry the minimum metadata required for temporal correctness, sensor provenance, transformation, and trust-aware policy.

### Required fields

- `observationId`
- `sensorId`
- `sensorModality`
- `observedAt`
- `ingestedAt`
- `frameRef`
- `measurement`
- `quality`

### Recommended optional fields

- `entityHint`
- `trustScore`
- `transformChainVersion`
- `metadata`
- `extensions`
- `classificationHypotheses`
- `sourceLatencyMs`
- `calibrationBundleVersion`

### Example structure

```json
{
  "observationId": "obs-123",
  "sensorId": "radar-alpha",
  "sensorModality": "radar",
  "observedAt": "2026-04-05T21:00:00Z",
  "ingestedAt": "2026-04-05T21:00:01Z",
  "frameRef": {
    "kind": "sensor_local",
    "sensorMountId": "mount-01"
  },
  "entityHint": "drone",
  "trustScore": 0.94,
  "quality": {
    "score": 0.88,
    "degraded": false
  },
  "measurement": {
    "kind": "radar",
    "rangeM": 12450.3,
    "azimuthRad": 0.43,
    "elevationRad": 0.06,
    "rangeRateMps": -32.0
  },
  "metadata": {
    "weatherBand": "light-rain"
  },
  "extensions": []
}
```

## Measurement payload pattern

The measurement body should be typed by modality but sparse within each type.

### Radar
Supports optional fields such as:

- range
- azimuth
- elevation
- range rate
- SNR
- track quality flags

### EO/IR
Supports optional fields such as:

- azimuth
- elevation
- image coordinates
- bounding box
- depth estimate
- classification hints

### ADS-B / telemetry
Supports optional fields such as:

- latitude / longitude / altitude
- ENU position if already transformed upstream
- velocity
- heading
- call sign / platform identifier
- staleness indicators

## WorldEvent

`WorldEvent` should be emitted whenever the canonical state changes in a way that matters to downstream systems or operators.

### Event types
- track_created
- track_updated
- track_confirmed
- track_coasting
- track_occluded
- track_dormant
- track_reacquired
- track_merged
- track_split
- track_dropped
- operator_review_requested

### WorldEvent requirements
Each event should include:

- canonical track identifier
- event type
- event timestamp
- confidence summary
- rationale summary
- relevant contributing local tracks
- policy mode used
- transform lineage reference where relevant

## WorldSnapshot

`WorldSnapshot` represents the current set of active canonical tracks and their latest state summaries.

It should include:

- snapshot timestamp
- site / sector identifier
- active canonical tracks
- latest confidence / lifecycle state
- associated local track references
- replay reference / sequence marker

## Versioning guidance

All contracts should be explicitly versioned.

Recommendations:
- semantic version contract metadata
- additive changes where possible
- extension blocks for client-specific data
- contract validation at ingress boundaries
