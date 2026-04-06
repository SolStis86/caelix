//! Correlation cadence from config.

use time::OffsetDateTime;

#[must_use]
pub fn correlation_due(
    last_run: Option<OffsetDateTime>,
    now: OffsetDateTime,
    cadence_ms: u64,
) -> bool {
    match last_run {
        None => true,
        Some(t) => (now - t).as_seconds_f64() * 1000.0 >= cadence_ms as f64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn first_run_is_due() {
        let now = datetime!(2026-04-06 12:00:00 UTC);
        assert!(correlation_due(None, now, 500));
    }
}
