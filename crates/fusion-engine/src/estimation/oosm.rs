//! Out-of-sequence measurement policy (config-driven).

use crate::config::schema::OosmMode;
use time::OffsetDateTime;

/// Result of applying OOSM policy to a late measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OosmDecision {
    BufferedReplay,
    ApproximateUpdate,
    DiscardWithEvidence,
}

/// `obs_time` is the observation time; `track_time` is the last committed track update.
/// Positive `track_time - obs_time` seconds means the measurement is **late**.
#[must_use]
pub fn decide_oosm(
    mode: OosmMode,
    obs_time: OffsetDateTime,
    track_time: OffsetDateTime,
    replay_window_s: f64,
) -> OosmDecision {
    let late_s = (track_time - obs_time).as_seconds_f64();
    if late_s <= replay_window_s {
        return OosmDecision::BufferedReplay;
    }
    match mode {
        OosmMode::BufferedReplay => OosmDecision::DiscardWithEvidence,
        OosmMode::Approximate => OosmDecision::ApproximateUpdate,
        OosmMode::DiscardWithEvidence => OosmDecision::DiscardWithEvidence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn inside_window_replays() {
        let t_obs = datetime!(2026-04-06 12:00:00 UTC);
        let t_tr = datetime!(2026-04-06 12:00:01 UTC);
        assert_eq!(
            decide_oosm(OosmMode::BufferedReplay, t_obs, t_tr, 2.0),
            OosmDecision::BufferedReplay
        );
    }

    #[test]
    fn outside_window_buffered_mode_discards() {
        let t_obs = datetime!(2026-04-06 12:00:00 UTC);
        let t_tr = datetime!(2026-04-06 12:01:00 UTC);
        assert_eq!(
            decide_oosm(OosmMode::BufferedReplay, t_obs, t_tr, 2.0),
            OosmDecision::DiscardWithEvidence
        );
    }

    #[test]
    fn approximate_accepts_late() {
        let t_obs = datetime!(2026-04-06 12:00:00 UTC);
        let t_tr = datetime!(2026-04-06 12:01:00 UTC);
        assert_eq!(
            decide_oosm(OosmMode::Approximate, t_obs, t_tr, 2.0),
            OosmDecision::ApproximateUpdate
        );
    }
}
