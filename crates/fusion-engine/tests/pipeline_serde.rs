use fusion_engine::contracts::{
    EntityClass, KinematicEnu, StateVector, TrackLifecycleState, TrackLineage, TrackState,
};
use time::OffsetDateTime;

#[test]
fn track_state_json_round_trip() {
    let t = TrackState {
        track_id: "T-1".to_string(),
        entity_class: EntityClass::Drone,
        lifecycle_state: TrackLifecycleState::Confirmed,
        last_update_at: OffsetDateTime::UNIX_EPOCH,
        created_at: OffsetDateTime::UNIX_EPOCH,
        sector_id: "north".to_string(),
        state_vector: StateVector::Drone(KinematicEnu {
            position_m: [1.0, 2.0, 3.0],
            velocity_mps: [0.1, 0.0, 0.0],
        }),
        covariance_6: vec![0.0_f64; 36],
        confidence: 0.9,
        trust_summary: 0.85,
        contributing_sensor_ids: vec!["radar-1".to_string()],
        lineage: TrackLineage {
            parent_track_ids: vec![],
            origin_observation_id: Some("obs-1".to_string()),
        },
    };
    let j = serde_json::to_string(&t).unwrap();
    let back: TrackState = serde_json::from_str(&j).unwrap();
    assert_eq!(back.track_id, t.track_id);
    assert_eq!(back.sector_id, t.sector_id);
    assert_eq!(back.covariance_6.len(), 36);
}
