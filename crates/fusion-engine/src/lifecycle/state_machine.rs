//! Track lifecycle transitions (MVP subset).

pub use crate::contracts::TrackLifecycleState;
use time::OffsetDateTime;

/// If the track has not been updated within `coasting_timeout_s`, move Tentative/Confirmed → Coasting.
#[must_use]
pub fn next_on_stale(
    state: TrackLifecycleState,
    last_update_at: OffsetDateTime,
    now: OffsetDateTime,
    coasting_timeout_s: f64,
) -> Option<TrackLifecycleState> {
    match state {
        TrackLifecycleState::Tentative | TrackLifecycleState::Confirmed => {
            let age = (now - last_update_at).as_seconds_f64().max(0.0);
            if age > coasting_timeout_s {
                Some(TrackLifecycleState::Coasting)
            } else {
                None
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn stale_moves_to_coasting() {
        let t0 = datetime!(2026-04-05 12:00:00 UTC);
        let t1 = datetime!(2026-04-05 12:01:00 UTC);
        assert_eq!(
            next_on_stale(TrackLifecycleState::Confirmed, t0, t1, 30.0),
            Some(TrackLifecycleState::Coasting)
        );
    }

    #[test]
    fn fresh_stays_put() {
        let t0 = datetime!(2026-04-05 12:00:00 UTC);
        let t1 = datetime!(2026-04-05 12:00:10 UTC);
        assert_eq!(
            next_on_stale(TrackLifecycleState::Confirmed, t0, t1, 30.0),
            None
        );
    }
}
