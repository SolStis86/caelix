//! Integration tests for config load + validation.

use fusion_engine::config::{
    from_json_str, validate_engine_config, ConfigValidationError, EngineConfig,
};
use std::fs;

fn fixture(name: &str) -> String {
    fs::read_to_string(format!(
        "{}/tests/fixtures/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    ))
    .unwrap_or_else(|e| panic!("read fixture {name}: {e}"))
}

#[test]
fn valid_min_fixture_loads() {
    let j = fixture("config_valid.min.json");
    let c = from_json_str(&j).expect("valid config");
    assert_eq!(c.site.id, "site-test");
    assert_eq!(c.sectors.len(), 1);
    assert_eq!(c.sensors.len(), 1);
}

#[test]
fn duplicate_sector_rejected() {
    let j = r#"{
        "site": {
            "id": "s",
            "fusionFrame": {
                "kind": "ENU",
                "origin": { "latDeg": 0, "lonDeg": 0, "altM": 0 }
            }
        },
        "sectors": [
            {
                "id": "a",
                "geometry": {
                    "type": "enuAxisAlignedBox",
                    "minEastM": 0,
                    "minNorthM": 0,
                    "maxEastM": 1,
                    "maxNorthM": 1
                }
            },
            {
                "id": "a",
                "geometry": {
                    "type": "enuAxisAlignedBox",
                    "minEastM": 0,
                    "minNorthM": 0,
                    "maxEastM": 1,
                    "maxNorthM": 1
                }
            }
        ],
        "sensors": [],
        "association": { "gateProbability": 0.9, "hypothesisDepth": 1, "hypothesisCap": 10 },
        "lifecycle": { "confirmObsCount": 1, "coastingTimeoutS": 1.0 },
        "correlation": { "asyncCadenceMs": 1 },
        "oosm": { "replayWindowS": 1.0 },
        "operatorReview": { "defaultMode": "optional" }
    }"#;
    let err = from_json_str(j).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("duplicate sector") || msg.contains("DuplicateSectorId"),
        "{msg}"
    );
}

#[test]
fn invalid_review_mode_fails_json_parse() {
    let j = r#"{
        "site": {
            "id": "s",
            "fusionFrame": {
                "kind": "ENU",
                "origin": { "latDeg": 0, "lonDeg": 0, "altM": 0 }
            }
        },
        "sectors": [],
        "sensors": [],
        "association": { "gateProbability": 0.9, "hypothesisDepth": 1, "hypothesisCap": 10 },
        "lifecycle": { "confirmObsCount": 1, "coastingTimeoutS": 1.0 },
        "correlation": { "asyncCadenceMs": 1 },
        "oosm": { "replayWindowS": 1.0 },
        "operatorReview": { "defaultMode": "banana" }
    }"#;
    assert!(from_json_str(j).is_err());
}

#[test]
fn deserialize_without_loader_still_validatable() {
    let mut c: EngineConfig = serde_json::from_str(&fixture("config_valid.min.json")).unwrap();
    assert!(validate_engine_config(&c).is_ok());
    c.site.id.clear();
    assert_eq!(
        validate_engine_config(&c),
        Err(ConfigValidationError::EmptySiteId)
    );
}
