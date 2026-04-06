//! Covariance aliases using deterministic linear algebra.

/// 3×3 covariance block (position or velocity sub-block).
pub type Covariance3 = nalgebra::SMatrix<f64, 3, 3>;
