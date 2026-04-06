//! Occlusion evidence thresholds.

use crate::contracts::OcclusionAssessment;

#[derive(Debug, Clone, Default)]
pub struct OcclusionPolicy {
    pub min_confidence: f32,
}

#[must_use]
pub fn is_likely_occluded(assessment: &OcclusionAssessment, min_confidence: f32) -> bool {
    assessment.is_occluded && assessment.confidence >= min_confidence
}
