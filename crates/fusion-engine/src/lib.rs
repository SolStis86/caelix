//! Fusion and association engine — MVP scaffolding (see `docs/fusion-engine/`).
//!
//! Wave-1 radar path: validate → route → ENU position → CV Kalman + χ² single-best association → world events.

pub mod association;
pub mod config;
pub mod contracts;
pub mod correlation;
pub mod diagnostics;
pub mod estimation;
pub mod frames;
pub mod ingress;
pub mod lifecycle;
pub mod models;
pub mod policy;
pub mod replay;

pub use association::SingleBestChi2Associator;
pub use config::EngineConfig;
pub use correlation::GreedyCorrelationMode;
pub use contracts::{
    AssociationAssignment, AssociationContext, AssociationResult, CanonicalTrackSummary,
    CorrelationContext, CorrelationMerge, CorrelationResult, EoirMeasurement, EntityClass,
    FrameRef, FusionContext, Innovation, KinematicEnu, LocalTrack, Measurement,
    MeasurementVector, ObservationEnvelope, ObservationExtension, OcclusionAssessment, Quality,
    RadarMeasurement, RationaleCode, ReviewMode, SensorModality, StateVector,
    TelemetryMeasurement, TrackLifecycleState, TrackLineage, TrackState, WorldEvent,
    WorldEventKind, WorldSnapshot,
};
pub use estimation::GaussianCvEstimator;
pub use models::measurement::eoir::EoirCartesianEnuModel;
pub use models::measurement::radar::RadarCartesianEnuModel;
pub use models::measurement::telemetry::TelemetryCartesianEnuModel;

use crate::diagnostics::DecisionTrace;

pub use diagnostics::FusionMetrics;

/// Bounded association solver interface (MHT implementation in later phases).
pub trait AssociationSolver {
    fn solve(
        &self,
        tracks: &[TrackState],
        observations: &[ObservationEnvelope],
        ctx: &AssociationContext,
    ) -> AssociationResult;
}

/// State prediction / update (UKF implementation in later phases).
pub trait StateEstimator {
    fn predict(&self, state: &TrackState, dt_s: f64) -> TrackState;
    fn update(&self, state: &TrackState, obs: &ObservationEnvelope) -> TrackState;
}

/// Modality-specific measurement model.
pub trait MeasurementModel {
    fn supports(&self, obs: &ObservationEnvelope) -> bool;
    fn predict_measurement(&self, state: &StateVector) -> MeasurementVector;
    fn innovation(&self, state: &TrackState, obs: &ObservationEnvelope) -> Innovation;
}

/// Pluggable occlusion evidence for lifecycle transitions.
pub trait OcclusionEvidenceProvider {
    fn assess(&self, track: &TrackState, ctx: &FusionContext) -> OcclusionAssessment;
}

/// Cross-sensor correlation strategy (async mode in MVP).
pub trait CorrelationMode {
    fn correlate(&self, tracks: &[LocalTrack], ctx: &CorrelationContext) -> CorrelationResult;
}

/// Top-level errors from the fusion façade.
#[derive(Debug, thiserror::Error)]
pub enum FusionError {
    #[error(transparent)]
    Validation(#[from] ingress::ValidationError),
    #[error(transparent)]
    Routing(#[from] ingress::RoutingError),
    #[error("radar observation has no Cartesian ENU position (hint or range+azimuth)")]
    InsufficientMeasurement,
}

fn world_event_track(
    track_id: &str,
    kind: WorldEventKind,
    ts: time::OffsetDateTime,
    confidence: f32,
    policy: ReviewMode,
    rationale_code: RationaleCode,
    rationale_summary: impl Into<String>,
) -> WorldEvent {
    let rationale_summary = rationale_summary.into();
    WorldEvent {
        schema_version: "world-event-v1.0".to_string(),
        canonical_track_id: track_id.to_string(),
        kind,
        event_timestamp: ts,
        confidence,
        confidence_band: None,
        rationale_code,
        confidence_summary: format!("{confidence:.2}"),
        rationale_summary,
        contributing_local_track_ids: vec![track_id.to_string()],
        policy_mode: policy,
        transform_lineage_ref: None,
    }
}

/// Owns configuration and will orchestrate pipeline stages.
pub struct FusionEngine {
    config: EngineConfig,
    tracks: std::collections::HashMap<String, TrackState>,
    hit_counts: std::collections::HashMap<String, u32>,
    next_track_seq: u64,
    estimator: GaussianCvEstimator,
    associator: SingleBestChi2Associator,
    last_correlation_at: Option<time::OffsetDateTime>,
    correlator: GreedyCorrelationMode,
    /// Emitted world events in ingest order (replay / inspection).
    pub event_journal: Vec<WorldEvent>,
    pub decision_trace: DecisionTrace,
    pub metrics: FusionMetrics,
}

impl FusionEngine {
    #[must_use]
    pub fn new(config: EngineConfig) -> Self {
        let estimator = GaussianCvEstimator::default();
        let chi2 =
            crate::association::chi2_gate_threshold_3dof(config.association.gate_probability);
        Self {
            config,
            tracks: std::collections::HashMap::new(),
            hit_counts: std::collections::HashMap::new(),
            next_track_seq: 1,
            estimator: estimator.clone(),
            associator: SingleBestChi2Associator {
                sigma_meas_m: estimator.sigma_pos_meas_m,
                chi2_threshold: chi2,
            },
            last_correlation_at: None,
            correlator: GreedyCorrelationMode::default(),
            event_journal: Vec::new(),
            decision_trace: DecisionTrace::default(),
            metrics: FusionMetrics::default(),
        }
    }

    fn finish_ingest_ok(
        &mut self,
        obs: &ObservationEnvelope,
        events: Vec<WorldEvent>,
    ) -> Result<Vec<WorldEvent>, FusionError> {
        self.metrics.on_ingest_completed();
        self.event_journal.extend(events.iter().cloned());
        self.decision_trace.push(
            "ingest",
            format!("obs={} events={}", obs.observation_id, events.len()),
            obs.observed_at,
        );
        Ok(events)
    }

    #[must_use]
    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    /// Local tracks (radar slice) for tests and diagnostics.
    #[must_use]
    pub fn local_tracks(&self) -> Vec<&TrackState> {
        self.tracks.values().collect()
    }

    fn build_local_tracks(&self) -> Vec<LocalTrack> {
        self.tracks
            .values()
            .map(|t| correlation::local_track_view(&self.config, t))
            .collect()
    }

    /// Run spatial correlation when [`EngineConfig::correlation`] cadence allows (merge proposals only).
    pub fn correlate_if_due(&mut self, now: time::OffsetDateTime) -> CorrelationResult {
        if !correlation::correlation_due(
            self.last_correlation_at,
            now,
            self.config.correlation.async_cadence_ms,
        ) {
            return CorrelationResult {
                decided_at: now,
                merges: vec![],
            };
        }
        self.last_correlation_at = Some(now);
        let locals = self.build_local_tracks();
        let ctx = CorrelationContext {
            site_id: self.config.site.id.clone(),
            correlation_time: now,
        };
        self.correlator.correlate(&locals, &ctx)
    }

    fn required_confirm_hits(&self, obs: &ObservationEnvelope) -> u32 {
        let trust = crate::policy::trust::effective_trust_heuristic(&self.config, obs);
        let lc = &self.config.lifecycle;
        lifecycle::required_hits_to_confirm(&lifecycle::ConfirmInputs {
            trust,
            base_hits: lc.confirm_obs_count,
            fast_trust: lc.fast_confirm_trust_threshold,
            fast_hits: lc.fast_confirm_obs_count,
        })
    }

    /// Advance coasting timeouts and emit [`WorldEventKind::TrackCoasting`] for stale tracks.
    pub fn tick(&mut self, now: time::OffsetDateTime) -> Vec<WorldEvent> {
        let timeout = self.config.lifecycle.coasting_timeout_s;
        let policy_mode = self.config.operator_review.default_mode;
        let mut events = Vec::new();
        for track in self.tracks.values_mut() {
            if lifecycle::state_machine::next_on_stale(
                track.lifecycle_state,
                track.last_update_at,
                now,
                timeout,
            ) == Some(TrackLifecycleState::Coasting)
            {
                track.lifecycle_state = TrackLifecycleState::Coasting;
                events.push(world_event_track(
                    &track.track_id,
                    WorldEventKind::TrackCoasting,
                    now,
                    track.confidence,
                    policy_mode,
                    RationaleCode::CoastingTimer,
                    "stale_update",
                ));
            }
        }
        events
    }

    /// Validate, route, associate, filter (radar + Cartesian ENU only for Wave 1).
    pub fn ingest(&mut self, obs: ObservationEnvelope) -> Result<Vec<WorldEvent>, FusionError> {
        if let Err(e) = ingress::validate_envelope(&obs) {
            self.metrics.on_ingest_validation_rejected();
            return Err(e.into());
        }
        let sector = match ingress::sector_for_observation(&self.config, &obs) {
            Ok(s) => s,
            Err(e) => {
                self.metrics.on_ingest_routing_rejected();
                return Err(e.into());
            }
        };
        let has_pos = frames::observation_has_position_meas(&obs);
        match obs.sensor_modality {
            SensorModality::Radar => {
                if !has_pos {
                    return Err(FusionError::InsufficientMeasurement);
                }
            }
            SensorModality::Eoir | SensorModality::Telemetry => {
                if !has_pos {
                    return self.finish_ingest_ok(&obs, vec![]);
                }
            }
            SensorModality::Unknown => return self.finish_ingest_ok(&obs, vec![]),
        }

        let policy_mode = self.config.operator_review.default_mode;
        let review = crate::policy::ReviewPolicy::from_config(&self.config.operator_review);
        let mandatory = review.confirmation_requires_review();
        let threshold = self.required_confirm_hits(&obs);
        let ctx = AssociationContext {
            sector_id: sector.clone(),
            site_id: self.config.site.id.clone(),
            scan_time: obs.observed_at,
            config_snapshot_id: String::new(),
        };

        let mut predicted: Vec<TrackState> = self
            .tracks
            .values()
            .filter(|t| t.sector_id == sector)
            .map(|t| {
                let dt = (obs.observed_at - t.last_update_at)
                    .as_seconds_f64()
                    .max(1e-3);
                self.estimator.predict(t, dt)
            })
            .collect();
        predicted.sort_by(|a, b| a.track_id.cmp(&b.track_id));

        let res = self
            .associator
            .solve(&predicted, std::slice::from_ref(&obs), &ctx);
        let assign = res
            .assignments
            .first()
            .expect("associator returns one row per observation");

        let mut events = Vec::new();

        if assign.is_new_track || assign.track_id.is_none() {
            let id = format!("lt-{}", self.next_track_seq);
            self.next_track_seq += 1;
            let Some(mut track) =
                estimation::initial_track_from_obs(&id, &sector, &obs, estimation::entity_class_from_obs(&obs))
            else {
                return Err(FusionError::InsufficientMeasurement);
            };
            events.push(world_event_track(
                &id,
                WorldEventKind::TrackCreated,
                obs.observed_at,
                track.confidence,
                policy_mode,
                RationaleCode::RadarEnuCv,
                "radar_enu_cv",
            ));
            self.hit_counts.insert(id.clone(), 1);
            if lifecycle::should_confirm(1, threshold) {
                if mandatory {
                    events.push(world_event_track(
                        &id,
                        WorldEventKind::OperatorReviewRequested,
                        obs.observed_at,
                        track.confidence,
                        policy_mode,
                        RationaleCode::OperatorReviewGate,
                        "operator_review_required",
                    ));
                } else {
                    track.lifecycle_state = TrackLifecycleState::Confirmed;
                    events.push(world_event_track(
                        &id,
                        WorldEventKind::TrackConfirmed,
                        obs.observed_at,
                        track.confidence,
                        policy_mode,
                        RationaleCode::LifecycleConfirmation,
                        "confirmed_hit_count",
                    ));
                }
            }
            self.tracks.insert(id, track);
            return self.finish_ingest_ok(&obs, events);
        }

        let tid = assign.track_id.clone().expect("existing track id");
        let pred = predicted
            .iter()
            .find(|t| t.track_id == tid)
            .expect("predicted set includes assigned track");
        let was_tentative = pred.lifecycle_state == TrackLifecycleState::Tentative;
        let was_coasting = pred.lifecycle_state == TrackLifecycleState::Coasting;

        let mut updated = self.estimator.update(pred, &obs);
        updated.last_update_at = obs.observed_at;
        if !updated.contributing_sensor_ids.contains(&obs.sensor_id) {
            updated.contributing_sensor_ids.push(obs.sensor_id.clone());
        }

        if was_coasting {
            updated.lifecycle_state = TrackLifecycleState::Confirmed;
            events.push(world_event_track(
                &tid,
                WorldEventKind::TrackReacquired,
                obs.observed_at,
                updated.confidence,
                policy_mode,
                RationaleCode::LifecycleConfirmation,
                "reacquired_after_coasting",
            ));
        }

        let count = self.hit_counts.entry(tid.clone()).or_insert(0);
        *count += 1;

        events.push(world_event_track(
            &tid,
            WorldEventKind::TrackUpdated,
            obs.observed_at,
            updated.confidence,
            policy_mode,
            RationaleCode::RadarEnuCv,
            "radar_enu_cv",
        ));

        if was_tentative && *count == threshold {
            if mandatory {
                events.push(world_event_track(
                    &tid,
                    WorldEventKind::OperatorReviewRequested,
                    obs.observed_at,
                    updated.confidence,
                    policy_mode,
                    RationaleCode::OperatorReviewGate,
                    "operator_review_required",
                ));
            } else {
                updated.lifecycle_state = TrackLifecycleState::Confirmed;
                events.push(world_event_track(
                    &tid,
                    WorldEventKind::TrackConfirmed,
                    obs.observed_at,
                    updated.confidence,
                    policy_mode,
                    RationaleCode::LifecycleConfirmation,
                    "confirmed_hit_count",
                ));
            }
        }

        self.tracks.insert(tid, updated);
        self.finish_ingest_ok(&obs, events)
    }
}

impl Default for FusionEngine {
    fn default() -> Self {
        Self::new(EngineConfig::default())
    }
}

#[cfg(test)]
mod trait_smoke {
    use super::*;
    use crate::contracts::{
        AssociationContext, AssociationResult, CorrelationContext, CorrelationResult,
        FusionContext, Innovation, LocalTrack, MeasurementVector, ObservationEnvelope,
        OcclusionAssessment, StateVector, TrackState,
    };

    struct NullPipeline;

    impl AssociationSolver for NullPipeline {
        fn solve(
            &self,
            _tracks: &[TrackState],
            _observations: &[ObservationEnvelope],
            _ctx: &AssociationContext,
        ) -> AssociationResult {
            AssociationResult::default()
        }
    }

    impl StateEstimator for NullPipeline {
        fn predict(&self, state: &TrackState, _dt_s: f64) -> TrackState {
            state.clone()
        }

        fn update(&self, state: &TrackState, _obs: &ObservationEnvelope) -> TrackState {
            state.clone()
        }
    }

    impl MeasurementModel for NullPipeline {
        fn supports(&self, _obs: &ObservationEnvelope) -> bool {
            true
        }

        fn predict_measurement(&self, _state: &StateVector) -> MeasurementVector {
            MeasurementVector::default()
        }

        fn innovation(&self, _state: &TrackState, _obs: &ObservationEnvelope) -> Innovation {
            Innovation::default()
        }
    }

    impl OcclusionEvidenceProvider for NullPipeline {
        fn assess(&self, _track: &TrackState, _ctx: &FusionContext) -> OcclusionAssessment {
            OcclusionAssessment::default()
        }
    }

    impl CorrelationMode for NullPipeline {
        fn correlate(
            &self,
            _tracks: &[LocalTrack],
            _ctx: &CorrelationContext,
        ) -> CorrelationResult {
            CorrelationResult::default()
        }
    }

    #[test]
    fn null_pipeline_traits_compile() {
        let _ = NullPipeline;
    }
}
