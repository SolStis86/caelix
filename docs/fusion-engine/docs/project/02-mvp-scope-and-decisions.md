# MVP Scope and Product Decisions

## Confirmed decisions

### Sensor ingress
The engine ingests a universal observation interface that:

- supports partial / sparse packets
- preserves typed measurement content for modality-specific estimation
- allows extensible metadata and future custom fields
- remains stable even as upstream integrations evolve

### Primary sensor set
Wave 1 sensor stack:

- radar
- EO/IR
- ADS-B / telemetry

### Primary entity classes
Wave 1 tracked classes:

- aircraft
- drones
- aerial munitions

### Association strategy
The MVP uses:

- **Multi-Hypothesis Tracking**
- **track-oriented tree management**
- a **safer but heavier** ambiguity posture

This means the engine prefers retaining multiple plausible explanations over prematurely collapsing them.

### State estimation
The MVP uses:

- **UKF** as the default estimator
- **IMM** with fixed per-class process model sets
- per-modality measurement models
- common-state fusion in ENU

### Partitioning
The MVP uses:

- **static spatial sectors**

This is preferred over dynamic clustering in Wave 1 because it is easier to test, reason about, debug, and replay.

### Trust model
The MVP uses:

- a **precision trust score**
- re-evaluated over time
- supplied and/or updated by policy, calibration, and sensor health inputs

Trust score affects:

- gating
- confirmation
- correlation
- reacquisition
- confidence outputs
- operator review triggers

### Confirmation
Track confirmation must be influenced by:

- sensor trust
- sensor accuracy / quality
- temporal consistency
- association count
- class plausibility

A trusted sensor may support fast confirmation in some deployments.

### Cross-sensor correlation
The long-term product should allow configurable behavior. For MVP:

- implement **asynchronous / eventually consistent** system-level correlation
- isolate it behind a boundary so synchronous modes can be added later

### OOSM handling
OOSM behavior should be configurable by deployment, rather than globally hardcoded.

The MVP supports:

- short-window buffered replay
- approximate late update
- discard-with-evidence logging for very late arrivals

### Occlusion
Occlusion behavior must be client-configurable and support multiple evidence sources.

### Reacquisition
Reacquisition should be driven by a weighted confidence score, not by a single hardcoded priority rule.

### Operator review
Operator review must be configurable and can be:

- optional
- recommended / flagged
- mandatory

This especially applies to:

- merge events
- split events
- low-confidence reacquisition
- high-impact confirmations

### Signature support
Signature-based matching is not part of MVP implementation, but the design must reserve clean insertion points for it.

## Explicit non-goals for MVP

The MVP should not attempt to fully solve:

- general-purpose signature embedding generation
- dynamic partitioning / clustering
- full synchronous global fusion across all sectors
- every possible modality or client-specific context model
- unconstrained hypothesis growth
- highly specialized particle-filter paths unless specifically required

## Delivery philosophy

The MVP should optimize for:

- correctness
- auditability
- bounded complexity
- deterministic behavior
- practical extensibility

It should not optimize first for theoretical maximum throughput at the expense of implementation clarity.
