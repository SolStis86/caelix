use fusion_engine::contracts::{
    FrameRef, Measurement, ObservationEnvelope, Quality, RadarMeasurement, SensorModality,
};
use fusion_engine::ingress::{validate_envelope, ValidationError};
use fusion_engine::replay::cmp_observations;
use std::fs;
use time::OffsetDateTime;

fn doc_example_envelope() -> ObservationEnvelope {
    let json = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/observation_radar.json"
    ))
    .expect("fixture");
    serde_json::from_str(&json).expect("parse fixture")
}

#[test]
fn observation_envelope_json_round_trip_matches_doc_example() {
    let obs = doc_example_envelope();
    assert_eq!(obs.observation_id, "obs-123");
    assert_eq!(obs.sensor_id, "radar-alpha");
    assert_eq!(obs.sensor_modality, SensorModality::Radar);
    assert_eq!(obs.entity_hint.as_deref(), Some("drone"));
    assert!((obs.trust_score.unwrap() - 0.94).abs() < f32::EPSILON);
    assert!((obs.quality.score - 0.88).abs() < f32::EPSILON);
    assert!(!obs.quality.degraded);
    assert!(matches!(
        obs.frame_ref,
        FrameRef::SensorLocal { ref sensor_mount_id } if sensor_mount_id == "mount-01"
    ));
    match &obs.measurement {
        Measurement::Radar(RadarMeasurement {
            range_m,
            azimuth_rad,
            elevation_rad,
            range_rate_mps,
            ..
        }) => {
            assert!((range_m.unwrap() - 12450.3).abs() < 1e-6);
            assert!((azimuth_rad.unwrap() - 0.43).abs() < 1e-9);
            assert!((elevation_rad.unwrap() - 0.06).abs() < 1e-9);
            assert!((range_rate_mps.unwrap() - (-32.0)).abs() < 1e-9);
        }
        _ => panic!("expected radar measurement"),
    }
    let again = serde_json::to_string_pretty(&obs).expect("serialize");
    let back: ObservationEnvelope = serde_json::from_str(&again).expect("deserialize");
    assert_eq!(back.observation_id, obs.observation_id);
    assert_eq!(back.sensor_id, obs.sensor_id);
}

#[test]
fn modality_measurement_mismatch_fails_validation() {
    let mut obs = doc_example_envelope();
    obs.measurement = Measurement::Radar(RadarMeasurement {
        azimuth_rad: Some(0.1),
        ..Default::default()
    });
    obs.sensor_modality = SensorModality::Eoir;
    assert_eq!(
        validate_envelope(&obs),
        Err(ValidationError::ModalityMeasurementMismatch)
    );
}

#[test]
fn deterministic_ordering_same_time_different_ids() {
    let t = OffsetDateTime::parse(
        "2026-04-05T21:00:00Z",
        &time::format_description::well_known::Rfc3339,
    )
    .expect("time");
    let a = ObservationEnvelope {
        schema_version: "observation-envelope-v1.0".to_string(),
        observation_id: "obs-b".to_string(),
        sensor_id: "s".to_string(),
        sensor_modality: SensorModality::Radar,
        observed_at: t,
        ingested_at: t,
        frame_ref: FrameRef::SensorLocal {
            sensor_mount_id: "m".to_string(),
        },
        measurement: Measurement::Radar(RadarMeasurement {
            azimuth_rad: Some(0.1),
            ..Default::default()
        }),
        quality: Quality {
            score: 0.5,
            degraded: false,
        },
        entity_hint: None,
        trust_score: None,
        transform_chain_version: None,
        metadata: None,
        extensions: vec![],
        classification_hypotheses: None,
        source_latency_ms: None,
        calibration_bundle_version: None,
        position_hint_enu_m: None,
    };
    let mut c = a.clone();
    c.observation_id = "obs-a".to_string();
    assert_eq!(cmp_observations(&c, &a), std::cmp::Ordering::Less);
    assert_eq!(cmp_observations(&a, &c), std::cmp::Ordering::Greater);
}
