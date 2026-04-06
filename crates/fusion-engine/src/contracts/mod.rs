//! Stable ingress and egress data shapes.

mod observation;
mod pipeline;
mod world_event;
mod world_snapshot;

pub use observation::{
    EoirMeasurement, FrameRef, Measurement, ObservationEnvelope, Quality, RadarMeasurement,
    SensorModality, TelemetryMeasurement,
};
pub use pipeline::{
    AssociationContext, AssociationResult, CorrelationContext, CorrelationResult, FusionContext,
    Innovation, LocalTrack, MeasurementVector, OcclusionAssessment, StateVector, TrackState,
};
pub use world_event::{WorldEvent, WorldEventKind};
pub use world_snapshot::{CanonicalTrackSummary, WorldSnapshot};
