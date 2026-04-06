# ADR-005: Use a sparse, extensible ObservationEnvelope

## Status
Accepted

## Decision
The ingress contract will use a universal `ObservationEnvelope` that is:

- sparse
- modality-aware
- extensible

## Rationale
The engine must accommodate partial packets, evolving upstream sources, and future metadata needs without repeatedly changing core pipeline semantics.

## Consequences
- measurement payloads remain typed by modality
- metadata and extension fields must be versioned carefully
- ingress validation must distinguish missing-versus-invalid fields
