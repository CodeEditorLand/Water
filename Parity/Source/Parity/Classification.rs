//! # WaterParity::Parity::Classification: per-surface parity outcome
//!
//! ## What this is
//!
//! The classification of one observed surface: `Match`, `Expected` (only
//! expected probe failures) or `Mismatch`.
//!
//! ## What it refuses
//!
//! - Nothing: a plain enum.

/// Outcome of classifying one observed surface.
pub enum Enum {
	Match,

	Expected,

	Mismatch,
}
