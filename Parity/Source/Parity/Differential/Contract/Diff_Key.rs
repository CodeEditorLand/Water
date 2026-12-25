//! # Parity::Parity::Differential::Contract::Diff_Key: Diff Key
//!
//! ## Contract
//!
//! - Leaf `Diff_Key` of `Parity::Parity::Differential::Contract`; the parent
//!   router contract applies.

/// One differential diff entry keyed without its seed.
pub(in crate::Parity::Comparison::Differential) type Type =
	(String, String, String, String, String, String, String, bool);
