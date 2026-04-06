# Project Overview

## Purpose

The Fusion and Association Engine is responsible for converting noisy, asynchronous, and heterogeneous observations into stable, auditable, confidence-aware tracks that can be consumed by the wider platform.

The engine exists to answer five core questions reliably:

1. Which observations belong to which entities?
2. When should a new entity track begin?
3. What is the best current estimate of the entity's state?
4. How should the engine react to ambiguity, delay, occlusion, and conflicting evidence?
5. How should the platform expose identity continuity, uncertainty, and rationale to downstream systems and operators?

## Product framing

This is not only a tracking subsystem. It is a **belief-management subsystem** for dynamic entities.

That means the design must support:

- deferred commitment under ambiguity
- explicit uncertainty propagation
- deterministic replay
- inspectable evidence lineage
- policy-driven lifecycle behavior
- future extension for richer signatures and custom deployment policies

## MVP objective

Deliver a production-usable MVP that is:

- operationally useful in realistic air-domain scenarios
- technically bounded enough to build and validate in phases
- extensible enough to support later signature, review, and deployment customization

## MVP operational focus

### Sensor stack
- radar
- EO/IR
- ADS-B / telemetry

### Entity classes
- aircraft
- drones
- aerial munitions

### Core architecture
- track-oriented MHT for association
- UKF for nonlinear state estimation
- IMM with fixed model sets per entity class
- per-sensor local tracking plus system-level correlation
- ENU as the common fusion frame
- static sectors for partitioning
- configurable OOSM handling
- configurable operator review gates
- trust-aware confirmation and correlation

## Success criteria

The MVP should be considered successful if it can:

- ingest sparse observations through a stable universal contract
- maintain believable tracks under asynchronous multi-sensor input
- preserve track continuity through moderate ambiguity and short dropouts
- expose why a track was confirmed, merged, split, coasted, reacquired, or dropped
- support deterministic replay from recorded input and configuration
- give the product team a credible base for later signature-aware and client-configurable extensions
