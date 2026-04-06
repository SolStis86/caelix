# 03d. Multi-Site Federation Model

## Purpose

This document addresses how the Caelix platform operates across multiple geographically distributed sites. The original proposal (documents 03 and 08) defines a deployment topology of edge, regional/core, and central tiers, but treats each site as essentially independent. This document specifies the federation layer that enables cross-site entity correlation, policy synchronisation, coordinated learning, and unified operational oversight.

Federation matters because many of the platform's target domains — port clusters, pipeline networks, airfield groups, distributed energy infrastructure — involve entities that move between sites. A vessel tracked at one port may appear at another. A drone observed at one substation may be the same one seen at a neighbouring facility. Without federation, each site is a silo, and the platform loses the ability to build a longitudinal picture of entity behaviour across a network of monitored locations.

---

## 1. Federation Scope

### 1.1 What federation enables

- **Cross-site entity correlation**: recognising that an entity observed at Site A is the same entity previously observed at Site B.
- **Shared signature pool**: signatures learned at one site are available for matching at other sites, accelerating recognition of known entities across the network.
- **Centralised policy management**: risk policies, zone definitions, and scoring configurations are authored centrally and distributed to sites, ensuring consistent grading.
- **Federated operator view**: operators can monitor multiple sites from a single console, with cross-site entity trails visible in a unified timeline.
- **Coordinated learning**: training data from multiple sites feeds a shared learning pipeline, improving model generalisation and reducing per-site cold-start time.

### 1.2 What federation does not change

- **Real-time fusion remains local**: each site runs its own fusion engine against its own sensors. Federation does not attempt global fusion — the latency and bandwidth costs are prohibitive, and the operational benefit is marginal for real-time grading.
- **Local autonomy under partition**: each site must operate independently if connectivity to the federation layer is lost. Federation is an enrichment, not a dependency.
- **Data sovereignty**: some deployments may have constraints on which data can leave a site boundary. The federation model must support selective sharing.

---

## 2. Federation Architecture

### 2.1 Topology

```
┌─────────────────────────────────────────────────────────────┐
│                    Federation Hub                            │
│  ┌──────────┐  ┌──────────────┐  ┌────────────────────┐     │
│  │ Global   │  │ Policy       │  │ Shared Signature   │     │
│  │ Entity   │  │ Distribution │  │ Pool               │     │
│  │ Registry │  │ Service      │  │                    │     │
│  └──────────┘  └──────────────┘  └────────────────────┘     │
│  ┌──────────┐  ┌──────────────┐  ┌────────────────────┐     │
│  │ Cross-   │  │ Federated    │  │ Training Data      │     │
│  │ Site     │  │ Operator     │  │ Aggregation        │     │
│  │ Correlator│  │ API          │  │                    │     │
│  └──────────┘  └──────────────┘  └────────────────────┘     │
└────────┬──────────────┬──────────────────┬──────────────────┘
         │              │                  │
    ┌────┴────┐    ┌────┴────┐       ┌────┴────┐
    │ Site A  │    │ Site B  │       │ Site N  │
    │ (local  │    │ (local  │       │ (local  │
    │  stack) │    │  stack) │       │  stack) │
    └─────────┘    └─────────┘       └─────────┘
```

Each site runs the full local stack (edge adapters, fusion engine, world model, risk engine, operator API). The federation hub provides cross-site services that enrich but do not replace local capabilities.

### 2.2 Hub deployment options

The federation hub can be deployed as:

- **Cloud-hosted central service**: suitable when all sites have reliable connectivity and data sovereignty allows cloud processing.
- **On-premise central node**: suitable for air-gapped or restricted networks.
- **Distributed hub**: hub services replicated across two or more locations for resilience. Requires consensus for the global entity registry.

The hub does not need to be co-located with any specific site. It operates on federated summaries, not raw sensor data, so its bandwidth requirements are modest.

---

## 3. Global Entity Registry

### 3.1 Purpose

The global entity registry maintains a cross-site index of entity identities. When a site observes an entity, it can query the registry to determine whether this entity has been seen at other sites.

### 3.2 What is registered

The registry stores lightweight entity records, not full world-model state:

```rust
pub struct FederatedEntityRecord {
    pub global_entity_id: String,
    pub originating_site_id: String,
    pub local_entity_id: String,
    pub best_label: Option<String>,
    pub entity_class: Option<String>,
    pub signature_refs: Vec<GlobalSignatureRef>,
    pub last_seen_site_id: String,
    pub last_seen_utc: i64,
    pub first_seen_utc: i64,
    pub sites_observed: Vec<SiteObservation>,
    pub federation_confidence: f32,
}

pub struct SiteObservation {
    pub site_id: String,
    pub local_entity_id: String,
    pub first_seen_utc: i64,
    pub last_seen_utc: i64,
    pub departure_vector: Option<KinematicSummary>,
    pub risk_grade_at_departure: Option<RiskGrade>,
}
```

### 3.3 Registration workflow

1. When a site's world model promotes an entity to Active, the site publishes a **registration event** to the federation hub containing the entity's classification, signature references, and kinematic summary.
2. The hub's cross-site correlator checks the incoming registration against existing federated records (see §4).
3. If a match is found, the local entity is linked to the existing global entity. The site receives the global entity ID and the cross-site history.
4. If no match is found, a new global entity record is created.
5. When the entity departs the site (transitions to Resolved or Dormant), the site publishes a **departure event** containing the departure vector, final risk grade, and updated signature references.

### 3.4 Global entity ID

The global entity ID is distinct from any site's local entity ID. Format: `G-{monotonic_counter}` or a UUID allocated by the hub.

Local entity IDs remain authoritative within each site. The global ID is a cross-reference, not a replacement. This avoids coupling site-internal operations to hub availability.

### 3.5 Registry consistency

The global entity registry is **eventually consistent**. Sites do not block on registry queries for real-time operations. The workflow is:

1. Site begins tracking an entity locally using its own entity lifecycle.
2. Site asynchronously queries the registry for potential cross-site matches.
3. If a match arrives, the site enriches its local entity with the global context (prior site observations, historical risk grades, known signatures).
4. If the hub is unreachable, the site continues operating without global context. When connectivity is restored, outstanding registrations and queries are replayed.

---

## 4. Cross-Site Entity Correlation

### 4.1 The matching problem

Cross-site correlation is harder than within-site fusion because:

- Sensors at different sites never observe the entity simultaneously (except in rare overlap zones).
- The entity may change appearance between sites (different lighting, weather, angle).
- Transit time between sites introduces temporal uncertainty.
- The entity's kinematic state at departure from Site A must be plausibly consistent with its arrival at Site B, accounting for transit.

### 4.2 Correlation scoring

The cross-site correlator scores candidate matches using:

**Signature similarity** (primary signal)
The entity's composite signature from Site A is compared against the arriving entity's signature at Site B. This uses the same embedding similarity infrastructure as within-site re-identification but with relaxed thresholds, since cross-site signatures may differ more due to environmental variation.

Weight: 0.40

**Kinematic plausibility** (transit model)
Given the entity's departure vector from Site A and the time elapsed, is it physically plausible that the entity could have arrived at Site B at the observed time and location? This requires a simple transit model:

- For maritime entities: estimated speed range × time elapsed → plausible arrival zone.
- For aerial entities: speed, heading, and altitude at departure → projected arrival corridor.
- For ground vehicles: road network distance / time → speed plausibility check.

Weight: 0.30

**Classification consistency**
The entity's classification at Site A should be compatible with the classification at Site B.

Weight: 0.15

**Telemetry consistency**
If the entity carries cooperative telemetry (ADS-B, AIS, transponder), claimed identifiers should match. But as established in document 04, external identifiers are hints, not ground truth.

Weight: 0.15

### 4.3 Correlation thresholds

| Decision | Threshold | Action |
|---|---|---|
| Automatic link | Combined score > 0.85 | Global entity linked automatically; sites notified |
| Candidate link | Combined score 0.60–0.85 | Candidate match surfaced to operator for confirmation |
| No match | Combined score < 0.60 | New global entity created |

Thresholds are configurable per entity class and per site pair (some site pairs may have well-known transit corridors that make matching easier).

### 4.4 Temporal matching window

The correlator only considers matches within a plausible temporal window:

- **Minimum transit time**: derived from the straight-line distance between sites and the maximum plausible speed for the entity class.
- **Maximum transit time**: derived from the distance and minimum plausible speed, with a configurable buffer (default: 2× minimum transit time).

Entities that departed Site A too recently (the entity cannot have arrived yet) or too long ago (the entity would have arrived before the observation) are excluded from candidate matching.

---

## 5. Policy Distribution

### 5.1 The problem

Risk grading must be consistent across sites. If Site A grades an entity as Elevated for approaching a restricted zone, and Site B has a similar zone with the same policy, the same behaviour should produce the same grade. Without centralised policy management, sites diverge over time as local operators tune thresholds independently.

### 5.2 Policy hierarchy

The platform supports a three-tier policy hierarchy:

**Global policies**
Authored and versioned centrally. Apply to all sites. Cannot be overridden locally. Examples: risk grade ladder definition, evidence retention requirements, learning gate controls.

**Site-class policies**
Authored centrally for a class of sites (e.g., "all port facilities" or "all airfield perimeters"). Can be overridden by site-specific policies where permitted. Examples: default zone types, standard factor weights, baseline escalation workflows.

**Site-specific policies**
Authored locally (with central review) for a single site. Override site-class policies for local conditions. Examples: specific zone geometries, local factor weight adjustments, site-specific allowlists.

### 5.3 Policy distribution workflow

1. Policy author creates or modifies a policy in the central policy registry.
2. The policy is reviewed and approved (see governance in document 04c).
3. The policy distribution service packages the policy with a version identifier and a digital signature.
4. Each site's policy agent pulls the latest policy bundle on a configurable schedule (default: every 5 minutes) or receives a push notification.
5. The site validates the signature, checks version compatibility, and activates the new policy.
6. The site's risk engine begins using the new policy version. The policy version is recorded in every risk assessment produced under it.

### 5.4 Policy conflict resolution

When a site-specific policy conflicts with a global policy:

- **Global policies always win** for safety-critical settings (grade ladder, evidence requirements, learning gates).
- **Site-specific policies win** for operational tuning (factor weights, zone geometries, allowlists), provided they fall within bounds set by the global policy (e.g., a site cannot set a factor weight to zero if the global policy defines a minimum of 0.1).

The policy distribution service validates that site-specific overrides fall within permitted bounds before accepting them.

---

## 6. Shared Signature Pool

### 6.1 Purpose

Signatures learned at one site are valuable at other sites. A vessel whose signature is learned at Port A should be recognisable when it arrives at Port B without requiring Port B to re-learn it from scratch.

### 6.2 Signature sharing model

Signatures are shared through a **publish-subscribe** model:

1. When a site's signature store produces a new or updated composite signature that meets quality thresholds (quality score > configurable minimum, sufficient modality diversity, human-confirmed or high-confidence), the site publishes the signature to the shared signature pool.
2. The shared pool indexes signatures by entity class, modality availability, and geographic region of origin.
3. Other sites subscribe to relevant signature categories. When a new shared signature arrives, it is added to the site's local retrieval index as a candidate for matching.

### 6.3 Signature privacy and filtering

Not all signatures should be shared. The sharing model supports:

- **Opt-out by site**: a site can mark specific signatures as local-only (e.g., for operational security reasons).
- **Classification filtering**: signatures can be shared only within sites of the same classification level.
- **Entity-class filtering**: sites can subscribe only to relevant entity classes (e.g., a maritime site subscribes to vessel signatures but not aircraft signatures).

### 6.4 Signature versioning across sites

When a signature is updated at its originating site (e.g., new modality evidence is added), the updated version is published to the shared pool. Other sites receive the update and refresh their local index. The shared pool maintains version history so sites can track how a signature has evolved.

---

## 7. Federated Operator View

### 7.1 Purpose

Operators monitoring a network of sites need a unified view that shows:

- Active entities across all sites, with cross-site trails.
- Risk grade distribution across the network.
- Cross-site correlation matches (confirmed and candidate).
- Policy version status per site.
- Site health and degradation status.

### 7.2 Architecture

The federated operator API aggregates data from site-level operator APIs. It does not replace them — site operators continue using their local API for real-time monitoring. The federated view is an additional layer for network-level oversight.

```
┌─────────────────────────────┐
│   Federated Operator UI     │
│   (network-level view)      │
└──────────┬──────────────────┘
           │
┌──────────┴──────────────────┐
│   Federated Operator API    │
│   (aggregation layer)       │
└───┬──────────┬─────────┬────┘
    │          │         │
┌───┴───┐ ┌───┴───┐ ┌───┴───┐
│Site A │ │Site B │ │Site N │
│Op API │ │Op API │ │Op API │
└───────┘ └───────┘ └───────┘
```

### 7.3 Data flow

The federated API receives:

- **Entity summary events** from each site (new entity, state change, risk grade change, departure, resolution). These are lightweight summaries, not full world-model state.
- **Cross-site correlation results** from the hub correlator.
- **Policy status reports** from each site's policy agent.
- **Health telemetry** from each site's observability stack.

The federated API does not receive raw observations or full evidence bundles. These remain at the site level and are retrieved on demand when an operator drills into a specific entity or incident.

### 7.4 Latency expectations

The federated view operates on a **nearline** cadence, not real-time:

| Data type | Expected freshness |
|---|---|
| Entity summary events | 5–30 seconds |
| Cross-site correlation matches | 30–120 seconds |
| Policy status | 1–5 minutes |
| Site health | 10–60 seconds |

This is acceptable because the federated view is for network-level awareness, not real-time tactical response. Real-time response is always site-local.

---

## 8. Federated Learning

### 8.1 Purpose

Training data from multiple sites, combined and curated, produces better models than any single site can produce alone. Federated learning enables this while respecting data residency constraints.

### 8.2 Approaches

The platform should support two federated learning modes:

**Centralised aggregation** (default when data can leave sites)
Training data (curated evidence bundles, labelled observations, resolved identity examples) is exported from each site to the central analytics tier. Training runs centrally on the aggregated dataset. Trained models are distributed back to sites via the model registry.

This is simpler, produces better models (the trainer sees all data), and is recommended when data sovereignty permits.

**Federated gradient aggregation** (when data must stay on-site)
Each site trains locally on its own data and publishes model gradients (not raw data) to the hub. The hub aggregates gradients and distributes updated model weights. This is more complex and produces slightly weaker models, but it satisfies data residency constraints.

The platform should implement centralised aggregation first and add federated gradient aggregation as a future capability if deployment constraints require it.

### 8.3 Cross-site evaluation

Regardless of training approach, model evaluation should include cross-site benchmarks:

- A model trained on Site A data should be evaluated on Site B replay scenarios (and vice versa) to measure generalisation.
- Site-specific fine-tuning should be tested against the cross-site benchmark to detect overfitting.
- Evaluation results are stored in the model registry alongside the model artifact.

---

## 9. Connectivity and Partition Handling

### 9.1 Design principle

Federation is an enrichment layer. Loss of connectivity to the federation hub must not degrade site-local operations.

### 9.2 Partition behaviour

| Component | Behaviour under hub partition |
|---|---|
| Local fusion | Unaffected |
| Local risk grading | Unaffected; uses last-known policy version |
| Local signature matching | Unaffected; uses locally cached shared signatures |
| Cross-site correlation | Suspended; entity registrations queued locally |
| Policy updates | Suspended; current policy remains active |
| Federated operator view | Stale; site marked as "last seen N minutes ago" |
| Shared signature updates | Suspended; new local signatures queued for publishing |

### 9.3 Reconnection reconciliation

When connectivity is restored:

1. Queued entity registrations are replayed to the hub in chronological order.
2. The hub processes them against registrations from other sites that arrived during the partition.
3. Any cross-site correlation matches that would have been found during the partition are produced and sent to the relevant sites.
4. Policy updates that were published during the partition are pulled and activated.
5. Shared signature updates are exchanged in both directions.

The reconciliation is idempotent — replaying the same registration twice produces the same result.

### 9.4 Conflict resolution

If two sites both create a global entity record for the same physical entity during a partition (because neither could see the other's registration), the hub detects the duplicate during reconciliation, merges the records, and notifies both sites of the resolved global entity ID.

---

## 10. Data Sovereignty and Access Control

### 10.1 Site-level data classification

Each site can configure what data is shared with the federation hub:

| Data class | Shareable | Notes |
|---|---|---|
| Entity summary (class, signature refs, kinematic summary) | Yes (default) | Core of cross-site correlation |
| Signature embeddings | Configurable | May be restricted for operational security |
| Risk grades | Configurable | May be sensitive in some contexts |
| Raw observations | No (default) | Too large and too sensitive for routine sharing |
| Evidence bundles | On-demand only | Retrieved via authenticated request for specific incidents |
| Operator annotations | Configurable | May contain sensitive operational judgments |

### 10.2 Access control model

The federation hub enforces access control at two levels:

- **Site-to-hub**: each site authenticates with the hub using mutual TLS and a site-specific service identity. The hub authorises each site's access based on its site classification and data sharing configuration.
- **Operator-to-federated-view**: operators accessing the federated view authenticate through the central identity provider and are authorised based on their site assignments and clearance level. An operator may see entities from their own site in full detail but only summaries from other sites.

---

## 11. Rust Implementation Guidance

### 11.1 New crates

Federation introduces two new crates to the workspace:

```text
crates/
├── federation-client/    # Site-side federation agent
└── federation-hub/       # Hub-side services (may be a separate deployable)
```

### 11.2 Federation client responsibilities

- Publish entity registration and departure events to the hub.
- Subscribe to cross-site correlation results.
- Pull policy updates and shared signatures.
- Queue events during hub partitions and replay on reconnection.
- Enforce site-level data sharing configuration.

### 11.3 Key traits

```rust
pub trait FederationClient {
    async fn register_entity(&self, record: LocalEntitySummary) -> Result<GlobalEntityRef, FederationError>;
    async fn report_departure(&self, entity_id: &str, departure: DepartureEvent) -> Result<(), FederationError>;
    async fn query_cross_site_matches(&self, signature: &CompositeSignature) -> Result<Vec<CrossSiteMatch>, FederationError>;
    async fn pull_policy_bundle(&self) -> Result<PolicyBundle, FederationError>;
    async fn pull_shared_signatures(&self, since: i64) -> Result<Vec<SharedSignature>, FederationError>;
}

pub trait CrossSiteCorrelator {
    fn correlate(&self, incoming: &FederatedEntityRecord, candidates: &[FederatedEntityRecord]) -> Vec<CorrelationResult>;
}
```

---

## 12. Deployment Considerations

### 12.1 Hub sizing

The federation hub is lightweight compared to site-level infrastructure:

| Resource | Sizing | Notes |
|---|---|---|
| CPU | 4–8 cores | Correlation scoring is the primary load |
| RAM | 16–32 GB | Global entity registry index, shared signature cache |
| Storage | 100 GB – 1 TB | Entity records, signature references, policy bundles |
| Network | 100 Mbps | Entity summaries and signatures; not raw sensor data |

### 12.2 Scaling with site count

| Site count | Hub scaling notes |
|---|---|
| 2–10 | Single hub instance sufficient |
| 10–50 | Consider partitioning the correlator by entity class or geographic region |
| 50+ | Hub replication with regional sharding; dedicated signature pool instances |

### 12.3 Hub availability

The hub should be deployed for high availability (active-passive or active-active), but hub downtime is tolerable because sites operate independently. The hub's availability target should be 99.9% (roughly 8 hours downtime per year), compared to 99.95%+ for site-local services.

---

## 13. Open Design Questions

To be resolved and recorded as ADRs:

1. Should the federation hub maintain a full transit model (road networks, shipping lanes, airways) for kinematic plausibility scoring, or should plausibility be based on simple distance/speed/time checks?
2. How should cross-site correlation confidence decay over time? An entity seen at Site A three months ago is a weaker match candidate than one seen yesterday.
3. Should federated operator access be role-based (site-bound roles) or attribute-based (clearance + need-to-know)?
4. What is the minimum signature quality score for sharing to the pool? Too low pollutes the pool; too high limits cross-site recognition.
5. Should the hub support multi-tenancy (multiple independent networks sharing hub infrastructure) or is one hub per network sufficient?
6. How should the platform handle conflicting risk grades for the same global entity across sites — surface both, take the higher, or re-evaluate centrally?

---

## 14. Relationship to Other Documents

- **Document 03** (Platform Architecture): the deployment topology in document 03 is extended with the federation hub tier.
- **Document 03c** (Latency Budgets): federation operates on nearline latency (seconds to minutes), not real-time. Site-local latency budgets are unaffected.
- **Document 04b** (Entity Lifecycle): the Resolved and Dormant states trigger federation events (departure, dormancy). Reacquisition may be enriched by cross-site correlation.
- **Document 05** (Learning Pipeline): federated learning extends the slow loop to aggregate training data or gradients across sites.
- **Document 06** (Risk Grading): policy distribution ensures consistent grading. Cross-site history may be an additional risk factor.
- **Document 08** (Infrastructure): the federation hub is a new deployment component with its own security boundary, access controls, and observability requirements.
