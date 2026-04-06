//! Track lifecycle transitions and evidence-rich events.

pub mod confirmation;
pub mod initiation;
pub mod merge;
pub mod reacquisition;
pub mod split;
pub mod state_machine;

pub use state_machine::TrackLifecycleState;
