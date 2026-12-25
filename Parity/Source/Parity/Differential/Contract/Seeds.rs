//! # Parity::Parity::Differential::Contract::Seeds: Seeds
//!
//! ## Contract
//!
//! - Leaf `Seeds` of `Parity::Parity::Differential::Contract`; the parent
//!   router contract applies.

/// Fixed deterministic fuzz seeds. The first seed is the recorded event count
/// used by the Water target so the receipt names a reproducible sample.
pub const Const:[u64; 3] = [459, 7, 20261220];
