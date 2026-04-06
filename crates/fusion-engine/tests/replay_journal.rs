//! Event journal and metrics grow with successful ingests.

use fusion_engine::contracts::{
    FrameRef, Measurement, ObservationEnvelope, Quality, RadarMeasurement, SensorModality,
};
use fusion_engine::{EngineConfig, FusionEngine};
use time::macros::datetime;

fn one_radar(hint: [f64; 3]) -> ObservationEnvelope {
    let t = datetime!(2026-04-06 15:00:00 UTC);
    ObservationEnvelope {
        schema_version: "observation-envelope-v1.0".to_string(),
        observation_id: "j1".to_string(),
        sensor_id: "radar-1".to_string(),
        sensor_modality: SensorModality::Radar,
        observed_at: t,
        ingested_at: t + time::Duration::seconds(1),
        frame_ref: FrameRef::SensorLocal {
            sensor_mount_id: "m".to_string(),
        },
        measurement: Measurement::Radar(RadarMeasurement {
            range_m: Some(100.0),
            azimuth_rad: Some(0.2),
            elevation_rad: Some(0.0),
            ..Default::default()
        }),
        quality: Quality {
            score: 0.88,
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
fn journal_and_metrics_on_ingest() {
    let mut eng = FusionEngine::new(EngineConfig::default());
    eng.ingest(one_radar([1.0, 2.0, 0.0])).unwrap();
    assert_eq!(eng.event_journal.len(), 1);
    assert_eq!(eng.decision_trace.records.len(), 1);
    assert_eq!(eng.metrics.ingest_completed, 1);
}
