# Performance Bounds and Operational Targets

## Philosophy

The MVP should target bounds that are:

- useful in realistic deployments
- conservative enough to build with confidence
- compatible with a heavier ambiguity posture

The original deep-dive suggests ambitious starting targets. For the MVP, the following ranges are more realistic while still delivering value.

## Recommended MVP bounds

### Association and latency
- p50 observation-to-local-update latency: **<= 20 ms**
- p95 observation-to-local-update latency: **<= 60 ms**
- local association pass per sector: **<= 120 ms** under burst load

### Capacity
- confirmed canonical tracks per sector instance: **250 steady / 500 burst**
- local active tracks across modalities per sector: **600+ practical target**
- per-cluster hypothesis cap: **80 default, 150 hard upper bound**

### Temporal handling
- OOSM replay window: **1-3 seconds**, default **2 seconds**
- hypothesis depth: **4-8 scans**, default **5**

### Correlation
- canonical correlation cycle: **<= 250 ms** at expected MVP load

## Why these bounds are sensible

These targets preserve the value of:

- safer/heavier MHT
- multi-sensor asynchronous updates
- trust-aware policy checks
- audit and replay visibility

without pretending the MVP should immediately hit the most aggressive future-state scaling claims.

## Load shedding

When the runtime budget is exceeded, the engine may adapt through:

- reduced hypothesis depth
- lower hypothesis caps
- more aggressive pruning
- increased review severity where needed

Any load-shed change must be surfaced in diagnostics.

## Non-functional acceptance criteria

The MVP should satisfy:

1. deterministic replay parity under identical input and config
2. bounded memory growth under normal steady-state operation
3. no silent fallback from strict policy to relaxed behavior
4. sector isolation for localized overload
5. clear diagnostics for latency and pruning pressure
