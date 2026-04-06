# 03c. Latency Budgets and Sizing Model

## Purpose

This document provides concrete performance targets, throughput assumptions, and resource sizing guidance for the Caelix platform. Without these numbers, the architecture is a shape without constraints — it cannot be validated against hardware, tested under load, or evaluated during accreditation.

The targets here are indicative starting points. They should be refined during Wave 1 using benchmark data from representative sensor loads and validated against deployment hardware during Wave 2. Every target should be recorded as a testable acceptance criterion.

---

## 1. End-to-End Latency Budget

The primary latency metric is **sensor-to-grade**: the time from a sensor observation arriving at the platform boundary to the risk grade for the affected entity being updated and available to the operator.

### 1.1 Latency breakdown

The sensor-to-grade path passes through the following stages. Each stage has an allocated budget:

| Stage | Component | Budget | Notes |
|---|---|---|---|
| L1 | Sensor adapter decode + validation | ≤ 5 ms | Per observation. Includes format parsing, timestamp assignment, provenance tagging, and schema validation. |
| L2 | Preprocessing + frame transform | ≤ 3 ms | Coordinate reprojection into fusion frame, clock normalisation, noise model lookup. |
| L3 | Observation bus transit | ≤ 10 ms | End-to-end bus latency from publish to consumer delivery. Includes serialisation, partitioning, and any durable write. |
| L4 | Gating + association | ≤ 15 ms | Per fusion cycle. Includes gate evaluation across all candidate track-observation pairs and MHT hypothesis update. |
| L5 | State estimation update | ≤ 5 ms | UKF predict + update for the associated track. Includes IMM mixing if active. |
| L6 | World model entity update | ≤ 5 ms | Entity state machine transition, identity belief update, signature reference refresh. |
| L7 | Risk grade evaluation | ≤ 20 ms | Full factor scoring, confidence calibration, explanation generation for the affected entity. |
| L8 | Operator API delivery | ≤ 5 ms | Push notification or subscription update to the operator UI. |
| **Total** | **Sensor to grade** | **≤ 68 ms** | |

### 1.2 Latency target summary

| Path | Target | Measurement point |
|---|---|---|
| Sensor to grade (real-time) | ≤ 100 ms p95 | Adapter ingress timestamp to risk API emission timestamp |
| Sensor to grade (stressed) | ≤ 200 ms p95 | Under peak observation rate with maximum track count |
| Sensor to world model update | ≤ 40 ms p95 | Adapter ingress to world model state change |
| Risk re-evaluation (state change) | ≤ 30 ms p95 | World model event to risk grade emission |
| Operator UI update | ≤ 150 ms p95 | Sensor observation to visual update on operator screen (includes UI rendering) |

### 1.3 Latency measurement

Latency must be measured end-to-end, not per-component, because queueing effects and contention dominate real-world performance. Each observation should carry:

- `source_timestamp_utc` — when the sensor produced the data
- `ingest_timestamp_utc` — when the adapter accepted it
- `fusion_timestamp_utc` — when the state estimate was updated
- `grade_timestamp_utc` — when the risk grade was emitted

These timestamps enable per-stage latency histograms in the observability system without intrusive instrumentation.

---

## 2. Throughput Assumptions

### 2.1 Observation rates by modality

These are representative rates for a moderately complex deployment (e.g., an airfield or port facility with mixed sensor coverage). Actual rates will vary by site and should be profiled during integration.

| Modality | Observation rate per source | Typical source count per site | Aggregate rate |
|---|---|---|---|
| EO video (detections) | 10–30 Hz per camera | 8–20 cameras | 80–600 obs/s |
| IR video (detections) | 5–15 Hz per camera | 4–10 cameras | 20–150 obs/s |
| Radar (plots/tracks) | 1–10 Hz per radar | 2–6 radars | 2–60 obs/s |
| LiDAR (detections) | 5–20 Hz per scanner | 2–8 scanners | 10–160 obs/s |
| ADS-B / AIS (telemetry) | 0.5–2 Hz per target | 10–200 targets | 5–400 obs/s |
| Geofence events | Event-driven | N/A | 1–20 events/s |

**Aggregate observation rate target**: the platform should sustain **1,500 observations per second per fusion instance** at p95 latency targets. Peak burst capacity should handle **3,000 obs/s** with graceful latency degradation (up to 200 ms p95).

### 2.2 Track and entity counts

| Metric | Nominal | Peak | Design ceiling |
|---|---|---|---|
| Concurrent confirmed tracks (per fusion instance) | 200 | 500 | 1,000 |
| Concurrent active entities (per world model instance) | 150 | 400 | 800 |
| Dormant entities retained | — | — | 5,000 |
| Candidate tracks (tentative, in initiation) | 50 | 200 | 500 |

### 2.3 Derived throughput

| Metric | Target |
|---|---|
| Association cycles per second | 10–30 (driven by fastest sensor rate) |
| World model state updates per second | 200–500 |
| Risk grade evaluations per second | 100–300 (one per entity state change, not per observation) |
| Evidence events written per second | 500–1,500 |

---

## 3. Resource Sizing

### 3.1 Edge node

The edge node runs sensor adapters, preprocessing, local buffering, and optionally selective inference.

| Resource | Sizing | Notes |
|---|---|---|
| CPU | 4–8 cores | Adapter decode is CPU-bound; one core per high-rate sensor source recommended |
| RAM | 8–16 GB | Buffer pool for observation batching and local cache |
| GPU / accelerator | Optional | Only required if running on-edge inference (e.g., video detection model) |
| Storage | 100–500 GB SSD | Local evidence cache for connectivity loss resilience; configurable retention |
| Network uplink | 50–200 Mbps | Depends on whether raw video is transmitted or only detection metadata |

**Scaling rule**: one edge node per sensor cluster. A sensor cluster is a co-located group of sensors (e.g., one radar + four cameras covering the same area). Avoid routing high-rate raw video across network boundaries if possible — run detection at the edge and transmit observation envelopes.

### 3.2 Core node (fusion + risk)

The core node runs the fusion engine, world model, risk grading, and operator API.

| Resource | Sizing | Notes |
|---|---|---|
| CPU | 16–32 cores | Fusion is the primary CPU consumer; MHT hypothesis management scales with track count × observation rate |
| RAM | 32–64 GB | World model state, hypothesis trees, active entity store, observation buffer |
| Storage | 500 GB – 2 TB SSD | Hot evidence store, recent observation index, risk assessment history |
| Network | 1 Gbps minimum | Observation bus ingress from edge nodes, operator API egress |

**Scaling rule**: one core node instance per spatial partition. For a single-site deployment with ≤ 500 tracks, one instance is sufficient. For multi-site or high-density deployments, partition spatially and add instances.

### 3.3 Central analytics node

The central node runs long-term storage, replay, training, and the model/policy registry.

| Resource | Sizing | Notes |
|---|---|---|
| CPU | 16–64 cores | Training workloads are bursty; can use spot/preemptible compute |
| RAM | 64–128 GB | Training dataset assembly, embedding computation |
| GPU | 1–4 GPUs | For signature embedding training and re-ID model training |
| Storage | 10–100 TB | Evidence archive, replay datasets, model artifacts, training data |
| Network | 1 Gbps minimum | Replay data retrieval, model distribution to edge/core |

**Scaling rule**: one central analytics environment per deployment. This can be cloud-hosted even if edge and core are on-premise. Training workloads are asynchronous and latency-tolerant.

---

## 4. Observation Bus Sizing

The observation bus is the critical transport layer between edge and core. Its sizing directly constrains platform throughput.

### 4.1 Message sizing

| Message type | Typical size | Notes |
|---|---|---|
| ObservationEnvelope (detection, no embedding) | 200–500 bytes | Position, bbox, class hypotheses, provenance |
| ObservationEnvelope (detection + embedding) | 2–8 KB | Includes a 256–1024 dim float32 embedding vector |
| ObservationEnvelope (telemetry) | 100–300 bytes | Position, velocity, heading, external ID |
| WorldEvent (track update) | 300–800 bytes | State vector, uncertainty, evidence refs |
| RiskAssessment | 1–4 KB | Factors, explanation text, evidence refs |

### 4.2 Bus throughput

| Metric | Target |
|---|---|
| Sustained ingest throughput | 10 MB/s per partition |
| Peak burst throughput | 30 MB/s per partition |
| Partition count per site | 4–16 (partitioned by spatial sector or sensor group) |
| Message retention (durable buffer) | 24–72 hours |
| End-to-end bus latency (publish to consume) | ≤ 10 ms p95 |

### 4.3 Back-pressure strategy

When the fusion engine cannot keep pace with observation ingress:

1. **Buffer**: the bus absorbs the burst using its durable buffer (this is the normal case for short bursts).
2. **Prioritise**: if the buffer fills beyond a high-water mark, prioritise observations by sensor trust tier — high-trust sources (radar, ADS-B) are consumed first; low-trust or redundant sources (overlapping cameras) are deferred.
3. **Shed**: if the buffer reaches critical fill level, drop the lowest-priority observations with logging. Dropped observations are recorded as evidence gaps so the risk engine can factor the data loss into confidence.
4. **Alert**: any shedding event triggers an operational alert so the deployment can be right-sized.

---

## 5. Fusion Engine Computational Budget

The fusion engine is the most computationally intensive component. This section breaks down its budget in more detail.

### 5.1 Per-cycle breakdown

For a single association cycle processing N observations against M tracks:

| Operation | Complexity | Budget at M=500, N=200 |
|---|---|---|
| Gate evaluation | O(M × N) | ~100,000 gate checks; ≤ 5 ms |
| Likelihood computation (gated pairs only) | O(G) where G = gated pairs | Typically G ≈ 0.05 × M × N = 5,000; ≤ 3 ms |
| MHT hypothesis update | O(H × G) where H = hypotheses | H capped at 200; ≤ 5 ms |
| Hypothesis pruning | O(H log H) | ≤ 1 ms |
| State estimation (UKF updates) | O(N × d³) where d = state dim | d=11; ≤ 5 ms for 200 updates |
| IMM mixing | O(M × K²) where K = model count | K=4; ≤ 1 ms |
| **Total per cycle** | | **≤ 20 ms** |

### 5.2 Cycle rate

The fusion engine should run at a rate determined by the fastest updating sensor, but no faster than necessary:

| Scenario | Recommended cycle rate |
|---|---|
| Video-dominated (25+ Hz cameras) | 10–15 Hz (batch multiple frames per cycle) |
| Radar-dominated (1–10 Hz) | 5–10 Hz |
| Telemetry-only | 1–2 Hz |
| Mixed sensors | 10 Hz baseline, adaptive |

Running faster than 15 Hz provides diminishing returns for most operational scenarios and increases computational load linearly.

---

## 6. Storage Budget

### 6.1 Evidence growth rate

| Data class | Rate per entity per hour | Notes |
|---|---|---|
| Observation references | 500–5,000 refs | Refs only; raw sensor data stored separately |
| State snapshots | 60–600 snapshots | One per significant state change or periodic checkpoint |
| Risk assessments | 10–100 assessments | One per grade change or periodic re-evaluation |
| Lifecycle events | 2–20 events | State transitions, identity updates |
| Signature updates | 1–10 updates | Embedding refreshes, match results |

### 6.2 Raw sensor data

| Modality | Rate per source | Daily per site (10 sources) |
|---|---|---|
| EO video (compressed H.265) | 2–10 Mbps | 2–10 TB |
| IR video (compressed) | 1–5 Mbps | 1–5 TB |
| Radar plots | 10–100 KB/s | 1–10 GB |
| LiDAR point clouds | 1–50 MB/s | 1–50 TB |
| Telemetry | 1–10 KB/s | 100 MB – 1 GB |

**Implication**: raw video and LiDAR dominate storage. The evidence store should reference raw data by pointer, not by copy. Raw data retention policy (hours, days, weeks) is the primary lever for storage cost control.

### 6.3 Storage tiering

| Tier | Data | Retention | Medium |
|---|---|---|---|
| Hot | Active entity state, recent observations, current risk | Always current | In-memory + SSD |
| Warm | Recent evidence (last 24–72 hours), replay-ready data | Days | SSD |
| Cool | Historical evidence, archived entities | Weeks–months | HDD or object store |
| Cold | Long-term archive, compliance retention | Months–years | Object store or tape |

---

## 7. Scalability Limits and Breakpoints

### 7.1 Single-instance limits

| Metric | Practical limit | Bottleneck |
|---|---|---|
| Observations per second | 3,000 | Association cycle CPU |
| Concurrent tracks | 1,000 | MHT hypothesis memory |
| Active entities | 800 | World model update throughput |
| Risk evaluations per second | 500 | Factor scoring CPU |

### 7.2 Scaling breakpoints

When single-instance limits are approached, the platform should scale horizontally:

| Trigger | Scaling action |
|---|---|
| Track count > 500 sustained | Spatial partitioning: split the monitored volume into sectors, each with its own fusion instance |
| Observation rate > 2,000/s sustained | Sensor partitioning: group sensors into clusters with dedicated adapter + fusion pipelines |
| Entity count > 500 sustained | World model sharding by spatial region |
| Risk evaluation queue depth growing | Risk engine replication with entity-affinity routing |

### 7.3 Cross-partition coordination

When the platform is partitioned, cross-partition events must be handled:

- **Track handoff**: an entity moving from one spatial partition to another requires a handoff protocol. The source partition transfers the entity state and evidence chain to the destination partition. The handoff is recorded as a lifecycle event.
- **Cross-partition correlation**: if sensors in different partitions observe the same entity (e.g., a radar in partition A and a camera in partition B overlap), the correlation engine must operate across partition boundaries. This adds latency (estimated 20–50 ms per cross-partition correlation) and should be minimised by aligning partition boundaries with sensor coverage.
- **Global entity registry**: a lightweight global registry tracks which partition owns each entity ID, enabling cross-partition queries without broadcasting.

---

## 8. Degraded Mode Performance

The platform must maintain defined performance levels even when components are degraded.

### 8.1 Sensor loss

| Condition | Expected impact |
|---|---|
| Loss of 1 camera (of N) | Negligible; remaining cameras maintain coverage. Track continuity unaffected. |
| Loss of all cameras | Fusion falls back to radar + telemetry. Track count may decrease (small objects lost). Latency unchanged. Identity confidence drops. |
| Loss of radar | Fusion relies on camera + telemetry. Range accuracy degrades. Association becomes harder for distant targets. |
| Loss of ADS-B/AIS | No cooperative telemetry. Identity must rely entirely on signatures. Risk grades for unidentified entities may increase. |
| Loss of all sensors except one modality | Platform continues operating with reduced confidence. All grades carry a sensor-loss confidence penalty. |

### 8.2 Compute degradation

| Condition | Response |
|---|---|
| Fusion CPU at 90%+ | Reduce MHT hypothesis tree depth. Increase pruning aggressiveness. Log degradation. |
| Risk engine queue backing up | Batch risk evaluations. Prioritise entities in sensitive zones. Defer re-evaluation of low-risk entities. |
| Observation bus partition full | Activate back-pressure and priority shedding (see §4.3). |
| Network partition (edge to core) | Edge buffers locally. Core operates on stale data with increasing uncertainty. Reconciliation on reconnect. |

### 8.3 Degraded mode latency targets

| Condition | Sensor-to-grade target |
|---|---|
| Normal operation | ≤ 100 ms p95 |
| Single sensor loss | ≤ 100 ms p95 |
| Heavy observation load (2x nominal) | ≤ 200 ms p95 |
| Compute degradation (80%+ CPU) | ≤ 300 ms p95 |
| Network partition (edge buffering) | Minutes (buffer-dependent) |

---

## 9. Benchmark Scenarios

The following scenarios should be used to validate performance targets during development and before deployment:

### 9.1 Baseline scenario
- 10 cameras, 2 radars, 1 ADS-B receiver
- 50 concurrent entities, 100 tracks
- 500 observations/s aggregate
- All systems nominal
- **Pass criteria**: sensor-to-grade ≤ 100 ms p95, zero observation drops

### 9.2 Dense scenario
- 20 cameras, 4 radars, 2 ADS-B receivers
- 300 concurrent entities, 500 tracks
- 1,500 observations/s aggregate
- **Pass criteria**: sensor-to-grade ≤ 150 ms p95, observation drops < 0.1%

### 9.3 Burst scenario
- Baseline sensor count
- Sudden influx of 200 new entities over 30 seconds (e.g., a shift change, vessel convoy, or airshow)
- Observation rate spikes to 3,000/s
- **Pass criteria**: sensor-to-grade ≤ 300 ms p95 during burst, recovery to ≤ 100 ms within 30 seconds of burst end, zero entity loss

### 9.4 Degraded scenario
- Baseline sensor count minus 50% of cameras
- Radar operating in degraded mode (reduced update rate)
- Core node at 85% CPU
- **Pass criteria**: sensor-to-grade ≤ 200 ms p95, explicit degradation logged, risk confidence penalties applied

### 9.5 Endurance scenario
- Baseline configuration
- 24-hour continuous run
- **Pass criteria**: no latency drift, no memory growth beyond 10%, no observation drops, evidence store growth within predicted bounds

---

## 10. Monitoring and Alerting Thresholds

Performance targets are only useful if violations are detected. The following metrics should be continuously monitored:

| Metric | Warning threshold | Critical threshold |
|---|---|---|
| Sensor-to-grade latency p95 | > 100 ms | > 200 ms |
| Observation ingest rate | > 80% of partition capacity | > 95% of partition capacity |
| Fusion cycle duration | > 30 ms | > 50 ms |
| MHT hypothesis count (max across clusters) | > 150 | > 200 |
| Track count | > 70% of design ceiling | > 90% of design ceiling |
| Observation drop rate | > 0 | > 0.1% |
| Evidence write latency p95 | > 20 ms | > 50 ms |
| Risk evaluation queue depth | > 50 | > 200 |
| Core node CPU utilisation | > 75% | > 90% |
| Core node memory utilisation | > 70% | > 85% |

---

## 11. Open Sizing Questions

To be resolved during Wave 1 benchmarking and recorded as ADRs:

1. What is the actual ratio of gated pairs to total track-observation pairs in representative deployments? This determines whether the association budget is realistic.
2. Should the fusion cycle rate be fixed or adaptive? Adaptive saves CPU when observation rates are low but introduces timing variability.
3. What is the optimal spatial partition granularity — fixed sectors, adaptive Voronoi cells, or sensor-coverage-aligned regions?
4. How much observation bus retention is needed to support OOSM reprocessing without impacting live throughput?
5. What is the acceptable evidence query latency for operator investigations (warm tier vs. cool tier)?
6. Should raw video be retained at the edge, the central analytics tier, or both?

---

## 12. Relationship to Other Documents

- **Document 03** (Platform Architecture): this document provides the quantitative constraints for the architecture described there.
- **Document 03b** (Fusion Deep-Dive): the fusion computational budget (§5) directly constrains the algorithm choices made in 03b. If MHT proves too expensive at scale, this is where the evidence will appear.
- **Document 04b** (Entity Lifecycle): entity count limits and lifecycle timing parameters must be consistent with the throughput targets here.
- **Document 07** (Delivery Plan): benchmark scenarios (§9) should be incorporated into Wave 1 and Wave 2 exit criteria.
- **Document 08** (Infrastructure): resource sizing (§3) feeds directly into infrastructure provisioning and the deployment topology.
