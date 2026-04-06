//! Radar vertical slice: ingest sequence → track created, updated, confirmed.

use fusion_engine::contracts::{
    FrameRef, Measurement, ObservationEnvelope, Quality, RadarMeasurement, SensorModality,
    WorldEventKind,
};
use fusion_engine::{EngineConfig, FusionEngine};
use time::macros::datetime;

fn radar_obs(
    id: &str,
    observed_at: time::OffsetDateTime,
    position_hint_enu_m: [f64; 3],
) -> ObservationEnvelope {
    ObservationEnvelope {
        schema_version: "observation-envelope-v1.0".to_string(),
        observation_id: id.to_string(),
        sensor_id: "radar-1".to_string(),
        sensor_modality: SensorModality::Radar,
        observed_at,
        ingested_at: observed_at + time::Duration::seconds(1),
        frame_ref: FrameRef::SensorLocal {
            sensor_mount_id: "mount-a".to_string(),
        },
        measurement: Measurement::Radar(RadarMeasurement {
            range_m: Some(500.0),
            azimuth_rad: Some(0.5),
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
        position_hint_enu_m: Some(position_hint_enu_m),
    }
}

#[test]
fn radar_ingest_emits_lifecycle_events() {
    let mut cfg = EngineConfig::default();
    cfg.lifecycle.confirm_obs_count = 2;
    let mut engine = FusionEngine::new(cfg);

    let t0 = datetime!(2026-04-05 22:00:00 UTC);
    let r1 = engine
        .ingest(radar_obs("obs-a", t0, [100.0, 200.0, 0.0]))
        .expect("ingest 1");
    assert!(r1.iter().any(|e| e.kind == WorldEventKind::TrackCreated));
    assert!(!r1.iter().any(|e| e.kind == WorldEventKind::TrackConfirmed));

    let t1 = datetime!(2026-04-05 22:00:02 UTC);
    let r2 = engine
        .ingest(radar_obs("obs-b", t1, [102.0, 200.0, 0.0]))
        .expect("ingest 2");
    assert!(r2.iter().any(|e| e.kind == WorldEventKind::TrackUpdated));
    assert!(r2.iter().any(|e| e.kind == WorldEventKind::TrackConfirmed));

    let tracks = engine.local_tracks();
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].lifecycle_state, fusion_engine::TrackLifecycleState::Confirmed);
}
