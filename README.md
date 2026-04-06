# Caelix — Platform Enhancement Documentation

This repository contains the enhanced and refined documentation for the Caelix geospatial entity awareness and risk grading platform.

It builds on the original proposal package (documents 00–10) with deeper architectural detail, formalised design decisions, and implementation-ready specifications.

## Structure

```
caelix/
├── crates/
│   └── fusion-engine/         # Fusion engine Rust crate (MVP scaffolding)
├── docs/
│   ├── architecture/          # Deep-dive architectural specifications
│   ├── decisions/             # Architecture Decision Records (ADRs)
│   ├── fusion-engine/         # Fusion module design pack (scope, ADRs, module plan)
│   ├── operations/            # Operator workflows and UX design
│   └── testing/               # Simulation, replay, and evaluation strategy
├── Cargo.toml                 # Workspace root
├── Cargo.lock                 # Committed for reproducible dependency resolution
└── README.md
```

## Rust workspace

The repository root is a Cargo workspace. Build and test the fusion engine crate with:

```bash
cargo build -p fusion-engine
cargo test -p fusion-engine
```

Implementation planning and module layout for this crate are documented in [docs/fusion-engine/README.md](docs/fusion-engine/README.md) (see `docs/fusion-engine/docs/implementation/02-rust-module-plan.md` for the target source tree).

**`Cargo.lock`**: checked in so CI and local builds resolve the same dependency versions (notably pinned `time` for compatibility with stable Cargo without edition-2024 requirements).

## Enhancement Plan

| Step | Topic | Status | Output location |
|------|-------|--------|-----------------|
| 1 | Fusion engine deep-dive | ✅ Complete | `docs/architecture/03b-fusion-engine-deep-dive.md` |
| 2 | Entity lifecycle state machine | ✅ Complete | `docs/architecture/04b-entity-lifecycle-state-machine.md` |
| 3 | Latency budgets and sizing model | ✅ Complete | `docs/architecture/03c-latency-budgets-and-sizing.md` |
| 4 | Schema evolution strategy | ✅ Complete | `docs/architecture/04c-schema-evolution-strategy.md` |
| 5 | Multi-site federation model | ✅ Complete | `docs/architecture/03d-multi-site-federation.md` |
| 6 | Operator experience and workflow design | ✅ Complete | `docs/operations/06b-operator-experience-and-workflows.md` |
| 7 | Simulation and synthetic testing strategy | ✅ Complete | `docs/testing/07b-simulation-and-synthetic-testing.md` |
| 8 | Cold-start strategy | ✅ Complete | `docs/operations/05b-cold-start-strategy.md` |
| 9 | Timeline and scope reconciliation | ✅ Complete | `docs/07c-timeline-and-scope-reconciliation.md` |
| 10 | Architecture Decision Records | Pending | `docs/decisions/` |

## Relationship to original proposal

The original proposal (documents 00–10) remains the canonical overview. These enhancement documents provide the implementation depth needed for design review, accreditation, and engineering execution.
