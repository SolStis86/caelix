# Policy and Lifecycle Model

## Policy-first principle

The engine should hardcode algorithms where necessary, but hardcoded policy should be minimized.

This system has to serve multiple deployments with different:

- sensor quality profiles
- operational risk tolerances
- operator workflows
- occlusion environments
- performance budgets

Therefore, confirmation, pruning, review, and delay handling should sit behind policy surfaces.

## Track states

Recommended lifecycle states:

- Tentative
- Confirmed
- Coasting
- Occluded
- Dormant
- Dropped
- Merged
- Split

## Confirmation policy

Confirmation should be score-based rather than only `N-of-M`.

### Inputs
- association count
- temporal consistency
- innovation quality
- sensor trust score
- sensor diversity
- class plausibility

### Modes
- standard confirmation
- trusted-sensor fast confirmation
- review-gated confirmation
- site-specific strict confirmation

## Coasting and occlusion

### Coasting
Used when observations are missing without affirmative context explaining the gap.

### Occluded
Used when the system has contextual evidence that the target is temporarily unobservable.

The distinction matters because occlusion should not be treated the same as unexplained track decay.

## Occlusion evidence provider

Occlusion should be plugin-driven.

### MVP-supported evidence inputs
- static blind-zone polygons
- radar shadow regions
- camera FOV masks
- site-configured coverage maps
- operator-asserted occlusion events

### Future candidates
- line-of-sight terrain models
- dynamic weather degradation fields
- mobile platform occlusion models

## Reacquisition policy

Reacquisition should use a weighted score.

### Recommended score dimensions
- kinematic continuity
- temporal continuity
- class consistency
- trust-weighted plausibility
- contextual plausibility
- signature similarity (reserved for post-MVP)

### Decision bands
- auto-reacquire
- review required
- reject

## Merge and split policy

### Merge
Can be:
- automatic
- automatic with review flag
- operator-mandatory

### Split
Can be:
- automatic
- automatic with review flag
- operator-mandatory

### Review triggers should consider
- confidence level
- mission criticality
- asset class
- whether one track is trusted-source-derived
- whether merge/split changes downstream risk or engagement posture

## OOSM policy modes

Recommended supported modes:

1. **Replay mode**
   - buffered retroactive insertion and re-propagation
   - bounded by configurable replay window

2. **Approximate late-update mode**
   - lower computational cost
   - used when delay is moderate but still relevant

3. **Discard-with-evidence mode**
   - no state mutation
   - preserves evidence for audit and replay

## Load-shedding policy

When computational budget is under pressure, the engine may adapt policy by:

- reducing hypothesis depth
- reducing hypothesis caps
- increasing pruning aggressiveness
- relaxing or tightening review thresholds depending on deployment needs

Any load-shed change should be visible in diagnostics and reflected in confidence interpretation.
