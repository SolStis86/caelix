# ADR-003: Use static sector partitioning for MVP

## Status
Accepted

## Decision
Partition the tracking volume into **static sectors** for Wave 1.

## Rationale
Static sectors are easier to:

- reason about
- validate
- replay
- debug
- operate under deterministic conditions

## Consequences
- sector handoff becomes an explicit event path
- future dynamic clustering remains possible but is deferred
