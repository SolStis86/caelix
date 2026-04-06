# ADR-001: Use track-oriented MHT

## Status
Accepted

## Context
The fusion engine must defer ambiguity, preserve auditability, and support deterministic replay under cluttered, asynchronous, multi-sensor conditions.

## Decision
Use **track-oriented Multi-Hypothesis Tracking** as the primary association strategy.

## Rationale
Track-oriented MHT provides:

- deferred commitment under ambiguity
- inspectable evidence lineage
- a bounded and operationally understandable hypothesis structure
- a good fit for replay and design review

## Consequences
- computational cost must be bounded through pruning discipline
- hypothesis structures must be serialisable
- deterministic ordering must be preserved
