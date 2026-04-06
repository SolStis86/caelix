# 04c. Schema Evolution Strategy

## Purpose

This document defines how the Caelix platform's data contracts evolve over time without breaking running services. Document 04 established the canonical contracts (ObservationEnvelope, WorldEntity, RiskAssessment) and stated the principle of "additive evolution over breaking changes." This document specifies the concrete mechanisms, tooling, and governance that make that principle enforceable.

Schema evolution is not a theoretical concern. In a multi-crate Rust workspace where contracts are shared dependencies, a single breaking change to `ObservationEnvelope` can cascade build failures across every crate that touches observations. In a deployed system with edge nodes, core services, and analytics pipelines potentially running different release versions simultaneously, an incompatible schema change can cause silent data corruption or service outages.

---

## 1. Design Constraints

The schema evolution strategy must satisfy these constraints:

1. **Rolling deployment**: edge nodes, core services, and analytics may be upgraded independently. A schema change must be readable by both the old and new version during the rollout window.
2. **Replay integrity**: historical data stored in the evidence archive must remain readable by current software. A replay of a 6-month-old incident must not fail because schemas have evolved.
3. **Multi-crate compilation**: schema changes should not force recompilation of unrelated crates. The contract crates (`obs-contracts`, `world-model`) should have stable APIs that change infrequently.
4. **Auditability**: every schema version must be identifiable, and every persisted record must carry the schema version that produced it.
5. **Performance**: serialisation and deserialisation overhead must remain within the latency budgets defined in document 03c. Schema evolution mechanisms that add significant per-message overhead are unacceptable.

---

## 2. Wire Format

### 2.1 Recommended format: Protocol Buffers (protobuf) for transport, serde for internal Rust APIs

**For inter-service transport** (observation bus, cross-node communication, evidence archival):

Protocol Buffers (proto3) is recommended because:

- Field numbering provides natural forward and backward compatibility.
- Unknown fields are preserved by default in proto3, so a newer producer can add fields that an older consumer ignores without error.
- Binary encoding is compact and fast, consistent with the latency budgets.
- Schema definition files (`.proto`) serve as machine-readable, versionable contracts.
- Tooling exists for validation, documentation generation, and cross-language support (relevant for any future non-Rust consumers).

**For internal Rust APIs** (within-process crate boundaries):

Rust's native type system with `serde` derives is used directly. The Rust types are the source of truth; protobuf definitions are generated or manually maintained as the transport projection. This avoids forcing every internal crate to depend on protobuf codegen.

### 2.2 Translation layer

A thin translation layer in each contract crate converts between the internal Rust types and the protobuf wire format:

```rust
// In obs-contracts crate
impl ObservationEnvelope {
    pub fn to_proto(&self) -> proto::ObservationEnvelope { /* ... */ }
    pub fn from_proto(p: proto::ObservationEnvelope) -> Result<Self, SchemaError> { /* ... */ }
}
```

This layer is the single point where compatibility logic lives. If a field is added in a newer schema version, the `from_proto` implementation provides a default value when reading older messages. If a field is removed, the `to_proto` implementation omits it, and older consumers ignore the missing optional field.

### 2.3 Why not pure serde for transport?

Serde with `bincode` or `MessagePack` is simpler within a pure-Rust ecosystem, but it lacks:

- Stable field numbering (struct field order changes can break binary compatibility).
- Built-in unknown-field preservation.
- A language-independent schema definition.
- Mature tooling for compatibility checking.

For internal crate APIs where both sides are compiled together, serde is fine. For messages that cross process or version boundaries, protobuf provides stronger guarantees.

---

## 3. Compatibility Rules

### 3.1 Compatibility levels

The platform defines three levels of schema compatibility:

**Full compatibility (required for all transport schemas)**
A new schema version is fully compatible if:
- Messages written by the old version can be read by the new version (forward compatible).
- Messages written by the new version can be read by the old version (backward compatible).

**Forward compatibility (minimum for evidence archival)**
Old data can be read by new software, but new data may not be readable by old software.

**Breaking (prohibited without explicit migration)**
Old and new versions cannot interoperate without data transformation.

### 3.2 Permitted changes (fully compatible)

The following changes are always safe and do not require a version bump on the major schema version:

| Change | Protobuf mechanism | Rust mechanism |
|---|---|---|
| Add a new optional field | New field number with `optional` or default value | New field with `#[serde(default)]` or `Option<T>` |
| Add a new enum variant | New enum value number | New variant with `#[serde(other)]` fallback on deserialisation |
| Add a new payload variant | New oneof member | New enum variant |
| Widen a numeric type | Change int32 to int64 | Change i32 to i64 (with From impl) |
| Add a new message type | New message definition | New struct |
| Deprecate a field | Mark as deprecated; stop writing | Mark as `#[deprecated]`; keep reading |

### 3.3 Prohibited changes (breaking)

The following changes are breaking and must not be made to a transport schema without a managed migration:

| Change | Why it breaks |
|---|---|
| Remove a field | Old consumers expecting the field will fail or get zero values silently |
| Rename a field | Protobuf uses numbers not names for wire format, but JSON/text formats break |
| Change a field's type incompatibly | e.g., string to int, float to bool |
| Reuse a field number | Old data with the old field type will be misinterpreted |
| Change field optionality from optional to required | Old producers not setting the field will produce invalid messages |
| Reorder enum variants (in non-numbered formats) | Deserialisation may assign wrong variant |

### 3.4 Managed breaking changes

When a breaking change is genuinely necessary (e.g., a fundamental restructuring of the observation payload), the process is:

1. **Introduce the new schema as a new message type** (e.g., `ObservationEnvelopeV2`) with a new set of field numbers.
2. **Run both schemas in parallel** during a transition window. Producers emit both old and new formats. Consumers accept both.
3. **Migrate persisted data** in the evidence store using an offline migration tool that reads old-format records and writes new-format records alongside them.
4. **Deprecate the old schema** once all producers and consumers have been upgraded and the migration is complete.
5. **Remove the old schema** only after the replay retention window has passed (i.e., no evidence in the warm or cool tiers still uses the old format).

The transition window duration depends on deployment rollout speed but should be planned for a minimum of 2 release cycles.

---

## 4. Schema Registry

### 4.1 What the registry does

The schema registry is a service (or structured repository) that:

- Stores every version of every schema definition.
- Enforces compatibility checks before a new schema version is accepted.
- Provides schema lookup by version identifier.
- Supports schema resolution for deserialisation of historical data.

### 4.2 Implementation approach

For the initial platform, a **repository-embedded registry** is sufficient. This means:

- Schema definitions (`.proto` files) live in the `obs-contracts` and `world-model` crates.
- Each schema file carries a version identifier in a comment or metadata field.
- CI/CD runs compatibility checks (using `buf` or a similar tool) on every PR that modifies a `.proto` file.
- The compatibility check compares the proposed schema against the last released version and rejects breaking changes.

If the platform scales to multiple independent teams or external consumers, a dedicated schema registry service (e.g., a Buf Schema Registry or a custom service backed by the policy registry) can be introduced later. The file-based approach is sufficient for a single-team workspace.

### 4.3 Schema version identifier

Every schema carries a version string with the format:

```
{schema_name}-v{major}.{minor}
```

- **Major** increments only for managed breaking changes (new message type).
- **Minor** increments for any additive change.

Examples:
- `observation-envelope-v1.0` — initial release
- `observation-envelope-v1.3` — three additive changes since initial release
- `observation-envelope-v2.0` — breaking restructure; v1 still supported during transition

### 4.4 Version in the wire format

Every serialised message includes its schema version. In protobuf, this is a string field at a well-known field number (field 1 by convention in Caelix schemas):

```protobuf
message ObservationEnvelope {
    string schema_version = 1;  // e.g., "observation-envelope-v1.3"
    string observation_id = 2;
    // ...
}
```

This enables the deserialiser to select the correct schema interpretation at read time, which is critical for replay of historical data.

---

## 5. Contract Crate Design

### 5.1 Crate structure

The contract crates are the most stability-critical crates in the workspace. Their structure should reflect this:

```text
crates/obs-contracts/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── envelope.rs          # ObservationEnvelope and payload types
│   ├── modality.rs           # SensorModality, TrustTier enums
│   ├── provenance.rs         # Provenance, calibration refs
│   ├── geo.rs                # GeoContext, frame types
│   ├── identity.rs           # IdentityBelief, IdentityCandidate
│   ├── risk.rs               # RiskAssessment, RiskGrade, RiskFactor
│   ├── lifecycle.rs          # EntityLifecycleEvent types
│   ├── compat.rs             # Version detection and migration helpers
│   └── proto/
│       ├── mod.rs            # Generated protobuf bindings
│       └── observation.proto # Schema definition
├── migrations/
│   ├── v1_0_to_v1_1.rs
│   └── v1_1_to_v1_2.rs
└── tests/
    ├── golden/               # Golden-file tests for serialisation stability
    │   ├── envelope_v1_0.bin
    │   ├── envelope_v1_1.bin
    │   └── envelope_v1_2.bin
    ├── compat_tests.rs       # Forward/backward compatibility tests
    └── roundtrip_tests.rs    # Serialise → deserialise identity tests
```

### 5.2 Golden-file tests

Golden-file tests are the primary defence against accidental schema breakage:

1. For each schema version, a representative message is serialised and saved as a binary file in `tests/golden/`.
2. On every CI run, the current code deserialises every golden file and verifies it produces the expected Rust struct.
3. If a code change causes a golden file to fail deserialisation, the change is flagged as potentially breaking.
4. New golden files are added whenever a schema version is released.

This ensures that current code can always read data produced by every previous version.

### 5.3 Dependency discipline

Contract crates should have minimal dependencies:

- `serde` and `serde_derive` for Rust serialisation.
- `prost` (or equivalent) for protobuf codegen.
- No runtime dependencies on other Caelix crates.
- No dependencies on async runtimes, network stacks, or storage layers.

This ensures that contract crates compile quickly, change infrequently, and can be depended on by every other crate without pulling in transitive complexity.

---

## 6. Migration Workflow

### 6.1 Adding a new field (non-breaking)

1. Add the field to the Rust struct with `Option<T>` or a sensible default.
2. Add the field to the `.proto` definition with a new field number.
3. Update the `to_proto` / `from_proto` translation to handle the new field, with a default when reading old messages.
4. Add a new golden-file test for the updated schema.
5. Verify all existing golden-file tests still pass.
6. Bump the minor schema version.
7. Deploy. No coordination required — old consumers ignore the new field; new consumers default it when reading old messages.

### 6.2 Deprecating a field

1. Mark the field as `#[deprecated]` in Rust and `[deprecated = true]` in protobuf.
2. Stop writing the field in producers (or write a sentinel value).
3. Keep reading the field in consumers for the duration of the replay retention window.
4. After retention expiry, the field can be ignored in code but must never have its field number reused.

### 6.3 Managed breaking change

1. Define the new message type (e.g., `ObservationEnvelopeV2`) in the `.proto` file with fresh field numbers.
2. Implement Rust types for both old and new versions.
3. Implement a `migrate_v1_to_v2` function in the `migrations/` module.
4. Update producers to emit both v1 and v2 during the transition window.
5. Update consumers to accept both v1 and v2, preferring v2 when available.
6. Run the offline migration tool against the evidence store to produce v2 copies of v1 records.
7. After all services are running v2-capable code and the migration is verified, stop emitting v1.
8. Retain v1 reading capability until the replay retention window for v1 data has expired.
9. Record the migration as an ADR.

---

## 7. Evidence Store Compatibility

### 7.1 The long-tail problem

The evidence store may contain records spanning months or years. Schema evolution must not make old evidence unreadable.

**Approach**: the evidence store always stores the `schema_version` alongside the serialised record. The deserialisation path uses this version to select the correct reader:

```rust
pub fn read_observation(bytes: &[u8]) -> Result<ObservationEnvelope, SchemaError> {
    let version = extract_schema_version(bytes)?;
    match version.as_str() {
        "observation-envelope-v1.0" => {
            let v1 = decode_v1_0(bytes)?;
            Ok(migrate_v1_0_to_current(v1))
        }
        "observation-envelope-v1.1" => {
            let v1_1 = decode_v1_1(bytes)?;
            Ok(migrate_v1_1_to_current(v1_1))
        }
        // ...
        current => decode_current(bytes),
    }
}
```

Each migration function is a pure transformation from an old type to the current type, filling in defaults for fields that didn't exist in the old version.

### 7.2 Migration chain management

As the number of versions grows, maintaining a migration from every historical version to the current version becomes expensive. The recommended approach:

- Maintain direct migrations from the two most recent major versions to current.
- For older versions, chain migrations: v1.0 → v1.1 → v1.2 → ... → current.
- Chained migrations are acceptable for replay (which is not latency-critical) but should not be on the hot path.
- When a major version is introduced, collapse all minor migrations within the old major version into a single v_old_latest → v_new migration.

---

## 8. CI/CD Integration

### 8.1 Compatibility gate

Every PR that modifies a `.proto` file or a contract crate Rust type triggers:

1. **Protobuf compatibility check**: `buf breaking --against .git#branch=main` (or equivalent) compares the proposed schema against the last released version and blocks breaking changes.
2. **Golden-file test suite**: all golden files are deserialised with the new code. Any failure blocks merge.
3. **Roundtrip test suite**: representative messages are serialised with the new code and deserialised with the new code. Failures block merge.
4. **Cross-version test** (on release branches): messages serialised with the previous release are deserialised with the new code, and vice versa.

### 8.2 Schema version enforcement

CI verifies that if any field has been added, modified, or deprecated, the schema version in the `.proto` file and in the Rust constant has been incremented. A version bump without a corresponding change is also flagged (to prevent pre-emptive version inflation).

### 8.3 Release artifact

When a schema version is released, the following artifacts are produced and stored in the model/policy registry:

- The `.proto` file for the version.
- A binary golden-file snapshot.
- A changelog entry describing the change.
- The migration function (if applicable).

---

## 9. Governance

### 9.1 Who can change a contract

Contract changes require review from:

- The **technical lead** (architectural consistency).
- At least one **downstream consumer owner** (to verify the change doesn't break their assumptions).
- The **ML owner** if the change affects signature or learning pipeline inputs.

Contract PRs should be flagged with a `schema-change` label for visibility.

### 9.2 Change frequency

Contract crates should change infrequently — ideally no more than once per delivery wave for minor changes, and no more than once per major release for breaking changes. If contracts are changing every sprint, it indicates that the domain model is not yet stable and the team should invest in stabilisation before adding features.

### 9.3 Deprecation timeline

| Phase | Duration | Actions |
|---|---|---|
| Announce deprecation | Sprint 0 | Mark field deprecated in code and docs |
| Stop writing | Sprint 1 | Producers stop emitting the field |
| Continue reading | Sprints 1–N | Consumers still accept old data with the field |
| Remove reading | After replay retention expiry | Code can ignore the field; field number remains reserved |

The replay retention expiry defines the minimum deprecation timeline. If the platform retains evidence for 12 months, deprecated fields must remain readable for 12 months.

---

## 10. Open Design Questions

To be resolved during Wave 1 and recorded as ADRs:

1. Should protobuf definitions be hand-maintained or generated from Rust types using a macro? Hand-maintained is more explicit but risks drift; generated is consistent but constrains Rust type design.
2. What tool should be used for protobuf compatibility checking — `buf`, `protolock`, or a custom CI script?
3. Should the schema registry be a static file set in the repository or a queryable service? The file-based approach is simpler initially but doesn't support runtime schema discovery.
4. What is the replay retention window — 6 months, 12 months, or indefinite? This directly determines how long old schema readers must be maintained.
5. Should contract crate releases be versioned independently from the rest of the workspace, or follow the workspace version?
6. Is there a need for schema-level access control (e.g., some fields only readable by certain services)?

---

## 11. Relationship to Other Documents

- **Document 04** (Data Contracts): this document specifies how the contracts defined there evolve over time. The types in document 04 are the v1.0 baseline.
- **Document 04b** (Entity Lifecycle): the `EntityLifecycleEvent` enum is a contract type subject to the evolution rules defined here.
- **Document 08** (Infrastructure): the CI/CD compatibility gate described in §8 must be integrated into the pipeline described in document 08.
- **Document 09** (Rust Workspace): the contract crate structure in §5 refines the workspace plan, particularly the `obs-contracts` and `world-model` crates.
- **Document 03c** (Latency Budgets): the serialisation overhead of protobuf must remain within the per-stage latency budgets. If protobuf encoding/decoding exceeds 1–2 ms per message, the format choice should be revisited.
