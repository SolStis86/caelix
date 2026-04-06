# 07c. Timeline and Scope Reconciliation

## Purpose

This document revisits the delivery plan from document 07 in light of the enhanced scope produced by the platform refinement process (documents 03b through 07b). The original plan proposed four delivery waves over approximately 24 weeks with a team of eight. The enhancement documents have added substantial depth — fusion algorithms, entity lifecycle, federation, operator workflows, simulation, and cold-start — that must be reconciled with the timeline, team capacity, and wave structure.

This is not a rewrite of the delivery plan. It is an honest assessment of what has changed, what fits, what doesn't, and what adjustments are recommended.

---

## 1. Scope Delta

### 1.1 What was added

| Enhancement | Original coverage | Added depth | Delivery impact |
|---|---|---|---|
| Fusion engine (03b) | One paragraph in doc 03 | MHT association, UKF/IMM estimation, OOSM handling, cross-sensor correlation, spatial partitioning | Significant: fusion is now a multi-month workstream, not a single task |
| Entity lifecycle (04b) | Implicit in world model | Nine-state machine, merge/split procedures, reacquisition, evidence chain model | Moderate: formalises what would have been discovered during implementation |
| Latency budgets (03c) | None | End-to-end budget, throughput targets, resource sizing, benchmark scenarios | Low direct effort; high indirect effect on architecture decisions |
| Schema evolution (04c) | One sentence in doc 04 | Protobuf transport, compatibility rules, golden-file testing, migration workflow, CI gates | Moderate: requires tooling and CI integration early |
| Federation (03d) | Absent | Global entity registry, cross-site correlation, policy distribution, shared signatures, federated learning | Large: entirely new subsystem; should be deferred |
| Operator experience (06b) | "Operator API / UI" placeholder | Role-based views, triage workflows, feedback capture, alert fatigue controls, replay mode | Large: requires UX design, API design, and frontend work |
| Simulation (07b) | Replay mentioned | Full simulation harness, sensor simulators, 15 canonical scenarios, evaluation engine, CI integration | Moderate-to-large: simulation crate plus scenario authoring |
| Cold-start (05b) | Absent | Three-phase deployment model, factor activation matrix, readiness metrics, pre-deployment checklist | Low direct effort; mostly operational procedure and configuration |

### 1.2 What didn't change

The core architectural decisions remain intact: Rust-first, canonical world-state contract, two-loop learning, belief-based identity, modular crate structure. The enhancement process deepened the design but did not invalidate the original architecture.

---

## 2. Original Timeline Assessment

The original plan (document 07):

| Wave | Scope | Duration | Start |
|---|---|---|---|
| Wave 1: Foundation | Schemas, adapters, bus, replay, basic track model | ~5 weeks | 7 Apr 2026 |
| Wave 2: Fusion | Multi-sensor association, world-state API, geofence engine | ~6 weeks | 20 May 2026 |
| Wave 3: Learning | Signature store, embeddings, re-ID, shadow learning | ~6 weeks | 20 Jun 2026 |
| Wave 4: Operations | Risk grading, operator workflow, evidence, security hardening | ~6 weeks | 1 Aug 2026 |

Total: ~23 weeks, ending mid-September 2026.

### 2.1 Where the original plan is tight

**Wave 1** is feasible as scoped. Schemas, adapters, and the observation bus are well-defined. The basic track model is straightforward. Replay tooling is important but bounded.

**Wave 2** is significantly underscoped. The fusion engine (document 03b) is now specified as MHT with IMM/UKF, cross-sensor correlation, and a full track lifecycle state machine. This is substantially more work than "multi-sensor association" implies. Six weeks for a team of 2–3 engineers working on fusion, world-state API, and geofence context is ambitious.

**Wave 3** is reasonably scoped but depends heavily on Wave 2 being complete — signatures and re-ID require stable tracks and a functioning world model. Any slip in Wave 2 cascades directly.

**Wave 4** packs risk grading, operator workflows (now a substantial design effort per document 06b), evidence workflows, and security hardening into six weeks. The operator experience alone — even without a full frontend implementation — requires API design, subscription model, and workflow logic that competes for the same engineering attention as risk grading.

### 2.2 Items not in the original timeline

- Federation (document 03d): entirely absent from the original four waves.
- Simulation harness (document 07b): the original plan mentions replay but not synthetic simulation.
- Schema evolution tooling (document 04c): no time allocated for protobuf setup, golden-file testing, or CI compatibility gates.
- Cold-start operational procedures (document 05b): no time allocated, though this is mostly configuration and documentation, not engineering.

---

## 3. Revised Wave Structure

### 3.1 Approach

The revision follows three principles:

1. **Do not extend individual waves beyond 6 weeks.** Longer waves lose focus and delay feedback.
2. **Add a fifth wave** to accommodate the scope that doesn't fit in four.
3. **Defer federation** to a post-initial-delivery phase. Federation is valuable but not required for single-site operational capability, which is the minimum viable deployment.
4. **Pull simulation forward.** The simulation harness should be available from Wave 2 onward, not built after the fact. It is a development tool, not just a testing tool.

### 3.2 Revised Gantt

```mermaid
gantt
    title Revised 5-Wave Delivery Plan
    dateFormat  YYYY-MM-DD

    section Wave 1 Foundation
    Canonical schemas + protobuf transport    :a1, 2026-04-07, 21d
    Adapter SDK + first two adapters          :a2, 2026-04-14, 21d
    Observation bus + replay tooling          :a3, 2026-04-21, 21d
    Schema evolution CI gates                 :a4, 2026-04-21, 14d
    Basic world-state object model            :a5, 2026-04-28, 14d
    Simulation harness scaffold              :a6, 2026-04-28, 14d

    section Wave 2 Fusion
    UKF + IMM state estimation               :b1, 2026-05-12, 28d
    MHT association + gating                 :b2, 2026-05-12, 35d
    Track lifecycle state machine            :b3, 2026-05-26, 21d
    Entity lifecycle state machine           :b4, 2026-06-02, 21d
    Cross-sensor correlation                 :b5, 2026-06-09, 21d
    Sensor simulators (radar, video)         :b6, 2026-05-19, 28d
    Scenarios S-01 through S-04              :b7, 2026-06-02, 14d

    section Wave 3 Learning + Risk
    Signature store + embeddings             :c1, 2026-06-23, 28d
    Re-identification service                :c2, 2026-07-01, 28d
    Risk grading engine (core)               :c3, 2026-06-30, 28d
    Policy DSL + factor definitions          :c4, 2026-07-07, 21d
    Shadow learning deployment path          :c5, 2026-07-14, 21d
    Scenarios S-05 through S-10              :c6, 2026-07-07, 21d

    section Wave 4 Operations
    Operator API + subscription model        :d1, 2026-07-28, 28d
    Alert queue + triage workflow            :d2, 2026-08-04, 21d
    Evidence timeline + explanation UI       :d3, 2026-08-04, 28d
    Feedback capture pipeline                :d4, 2026-08-18, 14d
    Operator replay mode                     :d5, 2026-08-18, 14d
    Cold-start configuration + docs          :d6, 2026-08-25, 7d

    section Wave 5 Hardening
    Security hardening                       :e1, 2026-09-01, 28d
    Accreditation evidence packs             :e2, 2026-09-08, 21d
    Full scenario suite (S-01–S-15)          :e3, 2026-09-01, 21d
    Endurance + adversarial testing          :e4, 2026-09-15, 14d
    Performance tuning + load testing        :e5, 2026-09-08, 21d
    Pre-deployment site preparation          :e6, 2026-09-22, 7d
```

### 3.3 Key changes from original plan

| Change | Rationale |
|---|---|
| Wave 1 includes schema evolution tooling and simulation scaffold | These are development infrastructure; paying the cost early prevents rework |
| Wave 2 expanded to 5 weeks for fusion | Fusion is now specified in detail (MHT, UKF, IMM, cross-sensor) and is the hardest subsystem |
| Wave 3 combines learning and risk grading | These can proceed in parallel — different engineers, shared dependency on world model |
| Wave 4 is entirely operator-focused | Operator experience is substantial enough to warrant a dedicated wave |
| Wave 5 added for hardening | Security, accreditation, performance tuning, and full test suite completion need dedicated time without feature pressure |
| Federation deferred to post-initial-delivery | Single-site capability is the MVP; federation adds value but not at the cost of core stability |
| Simulation scenarios built incrementally across waves | Scenarios test each wave's deliverables; building them alongside features ensures testability |

### 3.4 Revised total duration

~25 weeks (early April to late September 2026). This is only 2 weeks longer than the original plan but accommodates significantly more scope through better parallelisation and the addition of Wave 5.

---

## 4. Dependency Map

### 4.1 Critical path

The critical path runs through:

```
Schemas (W1) → Observation bus (W1) → MHT association (W2) → Entity lifecycle (W2) 
→ Signature store (W3) → Risk engine (W3) → Operator API (W4) → Security hardening (W5)
```

Any delay on this path delays the entire programme.

### 4.2 Parallel tracks

Several workstreams can proceed in parallel with the critical path:

| Parallel track | Runs alongside | Dependencies |
|---|---|---|
| Sensor simulators | Wave 2 fusion work | Requires schemas from Wave 1 |
| Policy DSL | Wave 3 risk engine | Requires risk factor schema from early Wave 3 |
| Operator UI design | Waves 2–3 | Requires API contract (can be designed before API is built) |
| Scenario authoring | Waves 2–4 | Requires simulation scaffold from Wave 1 and sensor simulators from Wave 2 |
| Cold-start documentation | Wave 4 | Requires risk engine and operator API to be defined |
| Accreditation evidence | Wave 5 | Requires all prior waves' outputs |

### 4.3 Hard dependencies

| Dependency | Blocks |
|---|---|
| Canonical schemas | Everything |
| Observation bus | Fusion, simulation, replay |
| Fusion engine (basic tracking) | Entity lifecycle, world model API |
| Entity lifecycle | Signature association, risk grading, operator entity views |
| World model API | Risk engine entity queries, operator API entity queries |
| Risk engine (core scoring) | Operator alert queue, explanation rendering |
| Operator API contract | Operator UI implementation, feedback pipeline |

---

## 5. Team Allocation

### 5.1 Original team shape (from document 07)

- 1 technical lead / architect
- 2–3 Rust backend engineers
- 1 geospatial / fusion engineer
- 1 ML engineer (re-ID and signature learning)
- 1 platform / DevSecOps engineer
- 1 product / operations analyst
- 1 QA / evaluation engineer

**Total: 8–9 people**

### 5.2 Revised allocation by wave

**Wave 1: Foundation (3 weeks effective, 6 weeks calendar)**

| Person | Focus |
|---|---|
| Tech lead | Schema design, architecture decisions, review |
| Rust eng 1 | Observation bus, replay tooling |
| Rust eng 2 | Adapter SDK, first adapters |
| Rust eng 3 | Schema evolution tooling, protobuf setup, CI gates |
| Fusion eng | Frame transforms, coordinate system infrastructure |
| DevSecOps | Build system, CI pipeline, container infrastructure |
| QA eng | Simulation harness scaffold, golden-file test setup |
| Product analyst | Operator workflow design (ahead of implementation) |
| ML eng | Signature schema design, embedding pipeline planning |

**Wave 2: Fusion (5 weeks)**

| Person | Focus |
|---|---|
| Tech lead | Fusion algorithm review, architecture decisions |
| Rust eng 1 | MHT association, gating |
| Rust eng 2 | Track lifecycle state machine |
| Rust eng 3 | Entity lifecycle, world model API |
| Fusion eng | UKF/IMM state estimation, cross-sensor correlation |
| DevSecOps | Observability setup, deployment tooling |
| QA eng | Sensor simulators (radar, video), scenarios S-01–S-04 |
| Product analyst | Operator UI wireframes, alert queue design |
| ML eng | Embedding model research, signature store schema |

**Wave 3: Learning + Risk (5 weeks)**

| Person | Focus |
|---|---|
| Tech lead | Risk engine architecture, policy DSL design |
| Rust eng 1 | Risk grading engine core |
| Rust eng 2 | Policy DSL, factor definitions |
| Rust eng 3 | Operator API contract, subscription model design |
| Fusion eng | Fusion tuning, performance optimisation |
| DevSecOps | Security controls design, secret management |
| QA eng | Scenarios S-05–S-10, evaluation engine |
| Product analyst | Feedback workflow design, operator testing |
| ML eng | Signature store, re-ID service, shadow learning |

**Wave 4: Operations (4 weeks)**

| Person | Focus |
|---|---|
| Tech lead | Integration review, operator API review |
| Rust eng 1 | Operator API implementation |
| Rust eng 2 | Alert queue, triage workflow logic |
| Rust eng 3 | Evidence timeline, explanation rendering |
| Fusion eng | Cross-sensor tuning, edge case handling |
| DevSecOps | Operator auth, session management |
| QA eng | Feedback pipeline, operator replay mode |
| Product analyst | Cold-start configuration, operator training materials |
| ML eng | Feedback integration, drift monitoring |

**Wave 5: Hardening (4 weeks)**

| Person | Focus |
|---|---|
| Tech lead | Accreditation review, architecture documentation |
| Rust eng 1 | Security hardening, signed artifacts |
| Rust eng 2 | Performance tuning, load testing |
| Rust eng 3 | Full scenario suite completion (S-11–S-15) |
| Fusion eng | Endurance testing, fusion regression suite |
| DevSecOps | Runtime hardening, mTLS, secret vaulting, CI release gates |
| QA eng | Adversarial testing, regression baseline, accreditation evidence |
| Product analyst | Pre-deployment site preparation, operator readiness |
| ML eng | Model validation gates, learning pipeline hardening |

---

## 6. Risk Assessment

### 6.1 Schedule risks

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Fusion complexity exceeds Wave 2 allocation | Medium | High — blocks everything downstream | Start with simpler GNN association, upgrade to MHT if time permits; MHT can be retrofitted post-MVP |
| Operator UI requires more frontend effort than planned | Medium | Medium — delays Wave 4 | Deliver API-first; UI can be a thin client initially, enhanced post-deployment |
| Schema evolution tooling takes longer than expected | Low | Medium — delays CI quality gates | Use manual compatibility checks if automated tooling slips; automate later |
| Simulation harness not ready for Wave 2 scenarios | Medium | Low-medium — reduces test coverage | Use replay with manually annotated ground truth as a fallback |
| ML pipeline underperforms on real data | Medium | Medium — re-ID and signature learning may not meet targets | Set conservative exit criteria for Wave 3; design the system to work (at lower quality) without learned signatures |

### 6.2 Scope risks

| Risk | Mitigation |
|---|---|
| Federation demand emerges before single-site is stable | Design federation interfaces (document 03d) but do not implement until single-site passes Wave 5 exit criteria |
| Stakeholders expect full capability during cold-start | Cold-start communication plan (document 05b §8) sets expectations explicitly |
| Accreditation requirements expand scope | Engage accreditor early (Wave 1) to lock requirements before Wave 5 |

---

## 7. Wave Exit Criteria (Revised)

### Wave 1 exit criteria

- At least two sensor modalities normalised into canonical observation envelopes.
- Observation bus delivering messages end-to-end with measured latency < 10 ms p95.
- Deterministic replay of a recorded scenario producing identical outputs.
- Schema evolution CI gate passing on every PR.
- Simulation harness scaffold running a trivial scenario (single entity, single sensor).
- Golden-file tests for all v1.0 schema types passing.

### Wave 2 exit criteria

- Track continuity through at least one sensor handoff (scenario S-03 passing).
- Merge/split reasoning recorded in evidence trail (scenario S-09 passing).
- Entity lifecycle state machine operational with all transitions tested.
- Cross-sensor correlation producing system-level tracks from radar + video.
- Scenarios S-01 through S-04 passing all track-level metrics.
- Fusion cycle time < 50 ms at 200 tracks, 500 observations (benchmark from document 03c).

### Wave 3 exit criteria

- Signature store populated from live or simulated observations.
- Re-identification matching a known entity after dropout (measured on replay benchmark).
- Risk grading engine producing explainable grades with factor scores and confidence.
- Policy DSL supporting at least spatial, identity, and sensor-trust factor categories.
- Shadow learning pipeline deployed and producing metrics.
- Scenarios S-05 through S-10 passing risk grading and identity metrics.

### Wave 4 exit criteria

- Operator API serving entity queries, alert queue, and evidence timeline.
- WebSocket subscription delivering entity updates to a connected client.
- Alert triage workflow (acknowledge, escalate, resolve) functional end-to-end.
- Feedback captured, stored, and visible in evidence chain.
- Operator replay mode functional for historical entity review.
- Cold-start configuration documented and testable.

### Wave 5 exit criteria

- All sensitive traffic encrypted (mTLS between services).
- Artifact provenance verifiable (signed model and policy bundles).
- Audit logs tamper-evident.
- Role separation enforced in operator API.
- Full scenario suite (S-01 through S-15) passing.
- 24-hour endurance scenario (S-12) passing with no latency drift or memory growth.
- Accreditation evidence pack produced and reviewed.
- Pre-deployment checklist (document 05b §7) completed for target site.

---

## 8. Deferred Scope

The following items are explicitly deferred to post-initial-delivery:

| Item | Document | Rationale for deferral |
|---|---|---|
| Federation hub | 03d | Requires single-site stability first; adds significant infrastructure |
| Cross-site entity correlation | 03d | Depends on federation hub |
| Shared signature pool | 03d | Depends on federation hub |
| Federated operator view | 03d | Depends on federation hub |
| Federated learning | 03d | Centralised learning sufficient for single-site |
| Adversarial scenario generation (automated) | 07b §7.1 | Manual scenario authoring sufficient initially |
| Full frontend UI implementation | 06b | API-first delivery; thin UI in Wave 4, rich UI post-deployment |
| Particle filter estimator | 03b | UKF sufficient for initial deployment; PF added if bimodal cases warrant |

### 8.1 Federation delivery estimate

If federation is approved post-initial-delivery, the estimated additional effort is:

| Component | Effort | Dependencies |
|---|---|---|
| Global entity registry | 3 weeks | Stable entity lifecycle |
| Cross-site correlator | 3 weeks | Signature store, transit models |
| Policy distribution service | 2 weeks | Stable policy DSL |
| Shared signature pool | 2 weeks | Stable signature store |
| Federation client (site-side) | 2 weeks | Registry and pool APIs |
| Federated operator API | 2 weeks | Stable operator API |
| Integration and testing | 2 weeks | All above |
| **Total** | **~16 weeks** | (4 engineers, ~4 calendar months) |

---

## 9. Decision Points

The following decisions should be made at specific points in the programme:

| Decision | When | Who decides | Options |
|---|---|---|---|
| MHT vs. simpler association | End of Wave 2, week 2 | Tech lead + fusion eng | Full MHT if on track; fall back to JPDA or GNN if behind |
| Protobuf vs. serde-only transport | Wave 1, week 2 | Tech lead | Protobuf if cross-version deployment confirmed; serde if single-version sufficient initially |
| Operator UI technology | Wave 3 | Tech lead + product analyst | Web (React/similar), desktop (Tauri), or API-only with third-party UI |
| Federation timing | Wave 5 review | System owner | Approve federation wave or defer further |
| Deployment target (cloud/on-prem/hybrid) | Wave 1 | System owner + DevSecOps | Affects infrastructure decisions throughout |

---

## 10. Relationship to Other Documents

- **Document 07** (Delivery Plan): this document supersedes the timeline in document 07. The workstream structure and backlog topics from document 07 remain valid; the phasing and exit criteria are updated here.
- **Document 03b–03d** (Architecture enhancements): the scope additions from these documents drive the Wave 2 expansion and the federation deferral.
- **Document 04b–04c** (Data model enhancements): entity lifecycle and schema evolution are now explicit Wave 1–2 deliverables.
- **Document 05b** (Cold-Start): cold-start configuration is a Wave 4 deliverable; cold-start operational readiness is a Wave 5 exit criterion.
- **Document 06b** (Operator Experience): operator-focused scope is consolidated in Wave 4 rather than mixed into Wave 4 of the original plan alongside risk grading and security.
- **Document 07b** (Simulation): simulation is distributed across waves rather than being a post-hoc testing activity.
