//! Timer-driven coasting and reacquisition.

use fusion_engine::contracts::{
    FrameRef, Measurement, ObservationEnvelope, Quality, RadarMeasurement, SensorModality,
    TrackLifecycleState, WorldEventKind,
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
            range_m: Some(300.0),
            azimuth_rad: Some(0.1),
            elevation_rad: Some(0.0),
            ..Default::default()
        }),
        quality: Quality {
            score: 0.85,
            degraded: false,
        },
        entity_hint: None,
        trust_score: Some(0.9),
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
fn tick_marks_coasting_then_reacquire() {
    let mut cfg = EngineConfig::default();
    cfg.lifecycle.confirm_obs_count = 5;
    cfg.lifecycle.coasting_timeout_s = 30.0;
    let mut engine = FusionEngine::new(cfg);

    let t0 = datetime!(2026-04-06 10:00:00 UTC);
    engine.ingest(radar("o1", t0, [10.0, 10.0, 0.0])).unwrap();

    let t_stale = t0 + time::Duration::seconds(120);
    let coast_ev = engine.tick(t_stale);
    assert!(coast_ev.iter().any(|e| e.kind == WorldEventKind::TrackCoasting));
    assert_eq!(
        engine.local_tracks()[0].lifecycle_state,
        TrackLifecycleState::Coasting
    );

    let t_back = t_stale + time::Duration::seconds(5);
    let ev = engine.ingest(radar("o2", t_back, [12.0, 10.0, 0.0])).unwrap();
    assert!(ev.iter().any(|e| e.kind == WorldEventKind::TrackReacquired));
    assert_eq!(
        engine.local_tracks()[0].lifecycle_state,
        TrackLifecycleState::Confirmed
    );
}
