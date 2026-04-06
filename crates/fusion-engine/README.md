# fusion-engine

Rust crate for track-oriented fusion: ingress validation, static sector routing, local CV filtering, lifecycle events, and correlation merge proposals.

## Scope (MVP vs target)

This crate intentionally implements a **mergeable MVP vertical slice**, not the full agreed end-state:

| In MVP today | Still out of scope / follow-up |
|--------------|--------------------------------|
| Typed config + semantic validation | Full MHT hypothesis trees + serializable pruning at scale |
| Radar / EOIR / telemetry Cartesian ingest + CV Kalman | UKF / IMM estimators (`ukf.rs` remains a stub hook) |
| χ² single-best association with **unique track usage per batch** | Multi-hypothesis batch assignment |
| Greedy **connected-component** correlation (disjoint clusters) | Full canonical assembly + temporal/trust-weighted scorer |
| Coasting / reacquire / mandatory review gate | Operator decision workflow after `OperatorReviewRequested` |
| OOSM **policy** (`decide_oosm`) + config modes | Buffered replay wired into `ingest` |
| Replay `event_journal` + `DecisionTrace` | WGS84/ECEF normalization (`FrameRef` variants reserved) |

Design references: [fusion-engine documentation pack](../../docs/fusion-engine/README.md), [remediation checklist](../../docs/fusion-engine/docs/project/remediation-checklist.md).

## Build

From this directory (no workspace root required):

```bash
cargo check
cargo test
```

From the repository workspace root:

```bash
cargo test -p fusion-engine
```

## Ingest contract

[`FusionEngine::ingest`](src/lib.rs) is optimized for **one observation per call** (the associator is batch-safe for unique track assignment, but the engine does not yet batch multiple scans per tick).
