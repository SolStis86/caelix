//! Mandatory operator review defers automatic confirmation.

use fusion_engine::contracts::{
    FrameRef, Measurement, ObservationEnvelope, Quality, RadarMeasurement, ReviewMode,
    SensorModality, TrackLifecycleState, WorldEventKind,
};
use fusion_engine::{EngineConfig, FusionEngine};
use time::macros::datetime;

fn radar(id: &str, t: time::OffsetDateTime, hint: [f64; 3]) -> ObservationEnvelope {
    ObservationEnvelope {
        schema_version: "observation-envelope-v1.0".to_string(),
        observation_id: id.to_string(),
        sensor_id: "radar-1".to_string(),
        sensor_modality: SensorModality::Radar,
        observed_at: t,
        ingested_at: t + time::Duration::seconds(1),
        frame_ref: FrameRef::SensorLocal {
            sensor_mount_id: "m".to_string(),
        },
        measurement: Measurement::Radar(RadarMeasurement {
            range_m: Some(400.0),
            azimuth_rad: Some(0.2),
            elevation_rad: Some(0.0),
            ..Default::default()
        }),
        quality: Quality {
            score: 0.9,
            degraded: false,
        },
        entity_hint: None,
        trust_score: Some(0.95),
        transform_chain_version: None,
        metadata: None,
        extensions: vec![],
        classification_hypotheses: None,
        source_latency_ms: None,
        calibration_bundle_version: None,
        position_hint_enu_m: Some(hint),
    }
}

#[test]
fn mandatory_review_blocks_track_confirmed() {
    let mut cfg = EngineConfig::default();
    cfg.lifecycle.confirm_obs_count = 2;
    cfg.operator_review.default_mode = ReviewMode::Mandatory;
    let mut engine = FusionEngine::new(cfg);

    let t0 = datetime!(2026-04-05 23:00:00 UTC);
    engine.ingest(radar("a", t0, [1.0, 2.0, 0.0])).unwrap();
    let t1 = datetime!(2026-04-05 23:00:02 UTC);
    let ev = engine.ingest(radar("b", t1, [2.0, 2.0, 0.0])).unwrap();

    assert!(ev.iter().any(|e| e.kind == WorldEventKind::OperatorReviewRequested));
    assert!(!ev.iter().any(|e| e.kind == WorldEventKind::TrackConfirmed));
    let tr = engine.local_tracks()[0];
    assert_eq!(tr.lifecycle_state, TrackLifecycleState::Tentative);
}
