use fusion_engine::contracts::{RationaleCode, ReviewMode, WorldEvent, WorldEventKind};
use time::macros::datetime;

#[test]
fn world_event_json_round_trip() {
    let ev = WorldEvent {
        schema_version: "world-event-v1.0".to_string(),
        canonical_track_id: "lt-1".to_string(),
        kind: WorldEventKind::TrackUpdated,
        event_timestamp: datetime!(2026-04-06 14:00:00 UTC),
        confidence: 0.91,
        confidence_band: Some(4),
        rationale_code: RationaleCode::RadarEnuCv,
        confidence_summary: "0.91".to_string(),
        rationale_summary: "radar_enu_cv".to_string(),
        contributing_local_track_ids: vec!["lt-1".to_string()],
        policy_mode: ReviewMode::Optional,
        transform_lineage_ref: None,
    };
    let j = serde_json::to_string(&ev).expect("ser");
    let back: WorldEvent = serde_json::from_str(&j).expect("de");
    assert_eq!(back.confidence, 0.91);
    assert_eq!(back.rationale_code, RationaleCode::RadarEnuCv);
    assert_eq!(back.confidence_band, Some(4));
}
