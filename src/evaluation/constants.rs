//! Shared numeric constants used throughout the `evaluation` module.
//!
//! This module stores commonly used `BigInt` values and size limits in one
//! place. This avoids creating the same values again and again or defining
//! them in multiple files.
//!
//! # Usage
//! ```ignore
//! use crate::evaluation::constants::{ZERO, ONE, MAX_SIZE};
//! ```

use num_bigint::BigInt;
use once_cell::sync::Lazy;

/// Maximum combined bit length of numerator and denominator.
/// If `numerator.bits() + denominator.bits()` exceeds this value,
/// the rational is considered too large to be useful and  may be reduced
/// to control the growth of intermediate values.
pub const MAX_SIZE: usize = 10_000;

/// Additive identity. Returned directly when a result is exactly zero.
pub static ZERO: Lazy<BigInt> = Lazy::new(|| BigInt::from(0i32));

/// Multiplicative identity. Used as a fast-return shortcut in multiplication.
pub static ONE: Lazy<BigInt> = Lazy::new(|| BigInt::from(1i32));

/// Negative one. Used in negation and sign-check shortcuts.
pub static MINUS_ONE: Lazy<BigInt> = Lazy::new(|| BigInt::from(-1i32));

/// Ten. Used in base-10 scaling and decimal conversion.
pub static TEN: Lazy<BigInt> = Lazy::new(|| BigInt::from(10i32));
