# ADR-007: Support configurable operator review gates

## Status
Accepted

## Decision
Operator review for merge, split, reacquisition, and selected confirmation decisions will be configurable as:

- auto
- flag
- mandatory

## Rationale
Different deployments have different operational risk tolerances.

## Consequences
- event contracts must support operator review requests
- policy must be able to escalate by class, confidence, or site
