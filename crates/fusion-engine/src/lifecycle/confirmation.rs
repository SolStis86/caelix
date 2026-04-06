//! Hit-count and trust-aware confirmation thresholds.

/// Inputs for computing how many observations are required before a tentative track may close.
#[derive(Debug, Clone, Copy)]
pub struct ConfirmInputs {
    pub trust: f32,
    pub base_hits: u32,
    /// Trust floor for the fast path; values **> 1.0** disable fast confirmation.
    pub fast_trust: f32,
    pub fast_hits: u32,
}

#[must_use]
pub fn required_hits_to_confirm(inputs: &ConfirmInputs) -> u32 {
    if inputs.fast_trust <= 1.0 && inputs.trust >= inputs.fast_trust {
        inputs.fast_hits.max(1)
    } else {
        inputs.base_hits.max(1)
    }
}

#[must_use]
pub fn should_confirm(hit_count: u32, required_hits: u32) -> bool {
    hit_count >= required_hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_path_uses_fewer_hits() {
        let i = ConfirmInputs {
            trust: 0.95,
            base_hits: 5,
            fast_trust: 0.9,
            fast_hits: 1,
        };
        assert_eq!(required_hits_to_confirm(&i), 1);
    }

    #[test]
    fn disabled_fast_falls_back() {
        let i = ConfirmInputs {
            trust: 0.99,
            base_hits: 3,
            fast_trust: 1.01,
            fast_hits: 1,
        };
        assert_eq!(required_hits_to_confirm(&i), 3);
    }
}
