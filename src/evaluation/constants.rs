//! This module stores size limits.

/// Maximum combined bit length of numerator and denominator.
/// If `numerator.bits() + denominator.bits()` exceeds this value,
/// the rational is considered too large to be useful and  may be reduced
/// to control the growth of intermediate values.
pub const MAX_SIZE: usize = 10_000;
