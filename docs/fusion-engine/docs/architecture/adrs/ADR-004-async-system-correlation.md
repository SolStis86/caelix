# ADR-004: Use asynchronous system-level correlation for MVP

## Status
Accepted

## Decision
Implement **asynchronous / eventually consistent** cross-sensor system-level correlation in MVP.

## Rationale
This keeps latency and failure isolation manageable while aligning with the two-tier architecture.

## Consequences
- canonical identity may lag local track updates slightly
- correlation cadence and freshness must be configurable
- synchronous modes may be added behind the same interface later
