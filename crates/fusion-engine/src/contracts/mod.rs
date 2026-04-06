//! Stable ingress and egress data shapes.

mod entity_class;
mod extensions;
mod observation;
mod pipeline;
mod rationale_code;
mod review_mode;
mod track_lifecycle;
mod world_event;
mod world_snapshot;

pub use entity_class::EntityClass;
pub use extensions::ObservationExtension;
pub use observation::{
    EoirMeasurement, FrameRef, Measurement, ObservationEnvelope, Quality, RadarMeasurement,
    SensorModality, TelemetryMeasurement,
};
pub use pipeline::{
    AssociationAssignment, AssociationContext, AssociationResult, CorrelationContext,
    CorrelationMerge, CorrelationResult, FusionContext, Innovation, KinematicEnu, LocalTrack,
    MeasurementVector, OcclusionAssessment, StateVector, TrackLineage, TrackState,
};
pub use rationale_code::RationaleCode;
pub use review_mode::ReviewMode;
pub use track_lifecycle::TrackLifecycleState;
pub use world_event::{WorldEvent, WorldEventKind};
pub use world_snapshot::{CanonicalTrackSummary, WorldSnapshot};
