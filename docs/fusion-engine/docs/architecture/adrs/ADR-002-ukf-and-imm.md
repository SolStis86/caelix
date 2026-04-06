# ADR-002: Use UKF + IMM with fixed per-class model sets for MVP

## Status
Accepted

## Context
The engine must handle nonlinear dynamics and nonlinear measurement models while remaining deterministic and practical to implement.

## Decision
Use:

- **UKF** as the default state estimator
- **IMM** for process model switching
- fixed process model sets per entity class in MVP

## Rationale
This preserves strong nonlinear performance without overcomplicating the MVP.

## Consequences
- process model membership must be configurable by class
- per-class tuning becomes an explicit implementation task
- future adaptive model-set work remains possible
