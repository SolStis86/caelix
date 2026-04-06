//! Track lifecycle state machine (stub).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackLifecycleState {
    Tentative,
    Confirmed,
}
