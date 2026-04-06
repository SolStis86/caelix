# ADR-006: Use a precision trust score as a policy input

## Status
Accepted

## Decision
Use a re-evaluated numeric trust score as an explicit policy input throughout the engine.

## Rationale
Sensor confidence should influence confirmation, gating, correlation, and review behavior.

## Consequences
- trust score provenance must be visible
- trust should not mutate evidence history invisibly
- trust policy must be configurable and replayable
