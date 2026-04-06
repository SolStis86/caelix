//! Reacquisition scoring (signature weight reserved at 0 for MVP).

/// Kinematic-only score in \([0, 1]\) from distance (metres). `signature_match` is reserved (weight 0).
#[must_use]
pub fn reacquisition_score(distance_m: f64, signature_match: f32) -> f32 {
    let _ = signature_match;
    let d = distance_m.max(1.0);
    (1.0_f64 / d).min(1.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearer_is_higher_score() {
        assert!(reacquisition_score(50.0, 0.0) > reacquisition_score(500.0, 0.0));
    }
}
