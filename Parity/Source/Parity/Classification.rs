//! # Parity::Parity::Classification: per-surface parity outcome
//!
//! ## Contract
//!
//! - `Enum`: the classification of one observed surface - `Match`, `Expected`
//!   (only expected probe failures) or `Mismatch`.
//!
//! ## Limits
//!
//! - A plain enum with no behaviour; `Classify::Fn` decides the value.

/// Outcome of classifying one observed surface.
pub enum Enum {

	/// No real mismatch and no expected probe failure.
	Match,

	/// No real mismatch, but at least one expected probe failure.
	Expected,

	/// A recorded error outside the expected probe failures, or two
	/// non-error rows with the same `ArgsBytes` and different `ResultBytes`.
	Mismatch,
}
