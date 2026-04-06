//! Track lifecycle transitions and evidence-rich events.

pub mod confirmation;
pub mod initiation;
pub mod merge;
pub mod reacquisition;
pub mod split;
pub mod state_machine;

pub use confirmation::{required_hits_to_confirm, should_confirm, ConfirmInputs};
pub use merge::merge_lineage;
pub use reacquisition::reacquisition_score;
pub use split::split_lineage;
pub use state_machine::TrackLifecycleState;
