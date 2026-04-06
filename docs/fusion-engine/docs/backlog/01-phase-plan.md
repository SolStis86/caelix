# Delivery Phase Plan

## Phase 0 — Foundations
Deliver:
- contracts and schema skeleton
- config schema
- transform lineage interfaces
- policy scaffolding
- ADR set
- deterministic ordering rules

Exit criteria:
- documents and interfaces stable enough for implementation
- replay requirements clearly encoded
- validation strategy agreed

## Phase 1 — Radar local tracker
Deliver:
- radar measurement model
- gating
- track-oriented MHT
- UKF + IMM baseline
- lifecycle state machine
- local replay artifacts

Exit criteria:
- radar-only scenario pack passes
- deterministic replay verified
- trusted confirmation path implemented

## Phase 2 — EO/IR local tracker
Deliver:
- EO/IR measurement model
- sparse video observation handling
- camera-blind-zone occlusion support
- local track outputs

Exit criteria:
- radar + EO/IR scenario pack passes
- occlusion transitions produce correct behavior

## Phase 3 — ADS-B / telemetry local tracker
Deliver:
- telemetry measurement model
- trust-aware stale/spoof penalties
- local telemetry track outputs

Exit criteria:
- radar + telemetry aircraft scenario pack passes
- low-trust telemetry behavior is explainable

## Phase 4 — System-level correlation
Deliver:
- async correlation mode
- canonical track assembly
- merge/split/reacquisition scoring
- operator review request events

Exit criteria:
- local-to-canonical correlation scenarios pass
- review gates behave as configured

## Phase 5 — Hardening
Deliver:
- OOSM configuration modes
- load shedding
- sector handoff
- capacity tuning
- operational diagnostics

Exit criteria:
- performance acceptance tests pass
- replay, diagnostics, and resilience are production-credible
