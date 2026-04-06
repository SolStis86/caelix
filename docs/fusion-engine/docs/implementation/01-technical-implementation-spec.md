# Technical Implementation Specification

## Objective

Implement a bounded, production-credible MVP of the Fusion and Association Engine that supports air-domain tracking with auditable identity continuity and configurable policy behavior.

## Scope

### Included in MVP
- universal sparse observation ingress
- radar local tracking
- EO/IR local tracking
- ADS-B / telemetry local tracking
- UKF + IMM
- track-oriented MHT
- lifecycle state machine
- trust-aware confirmation
- OOSM handling
- async cross-sensor correlation
- deterministic replay foundations
- operator review eventing

### Deferred beyond MVP
- signature-aware correlation logic
- dynamic sectoring
- synchronous global fusion
- advanced particle-filter branches
- broad modality expansion beyond the selected stack

## Primary technical assumptions

- Rust is the implementation language
- ENU is the default fusion frame
- matrix math uses a deterministic linear algebra library
- all nontrivial thresholds come from configuration
- hypothesis trees and major lifecycle events are serialisable
- transform chain lineage is preserved for replay

## Core implementation requirements

### 1. Ingress correctness
The engine must reject invalid messages, but allow sparse valid messages.

Ingress validation must distinguish:
- required missing fields
- optional absent fields
- type-invalid fields
- stale or inconsistent timestamps
- unknown extension payloads

### 2. Time correctness
The engine must always process observations against explicit event time.

It must support:
- predict-to-measurement-time
- bounded out-of-sequence replay
- deterministic sequencing in replay mode

### 3. Association discipline
MHT must be bounded by:
- configurable scan depth
- configurable per-cluster hypothesis caps
- probability-ratio pruning
- N-scan-back collapse
- deterministic tie-breaking

### 4. Estimation discipline
Each local tracker must:
- predict from last state timestamp to observation time
- apply the correct measurement model for the modality
- update UKF state and covariance
- update IMM model probabilities
- emit diagnostics for major innovation anomalies

### 5. Lifecycle discipline
Lifecycle transitions must be:
- explicit
- configuration-driven
- evented
- replay-visible

### 6. Correlation discipline
System-level correlation must:
- project candidate local tracks to a common comparison time
- compute kinematic consistency
- optionally incorporate class consistency
- incorporate trust score weighting
- produce a rationale summary for merge or canonical update decisions

## Engineering guardrails

- do not hardcode deployment policy inside algorithm modules
- do not assume complete measurement packets
- do not couple cross-sensor correlation tightly to local tracking internals
- do not make non-deterministic decisions without explicit seed / ordering control
- do not discard rationale for important lifecycle events
