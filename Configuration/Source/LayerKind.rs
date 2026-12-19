//! # Water::LayerKind: middleware kinds
//!
//! ## What this is
//!
//! The six layer kinds: `Middleware` (observe/mutate/trace/cache), `Guard`
//! (refuse), `Override` (replace provider by condition), `Retire` (typed
//! no-op or Upstream), `Rollback` (revert provider on failure), `Relay`
//! (follow `To`/`Via`).
//!
//! ## What it refuses
//!
//! - Nothing: a closed enum.

/// Layer kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	Middleware,

	Guard,

	Override,

	Retire,

	Rollback,

	Relay,
}

impl Enum {
	/// Stable string form used in rows and reports.
	pub fn Str(&self) -> &'static str {
		match self {
			Enum::Middleware => "Middleware",

			Enum::Guard => "Guard",

			Enum::Override => "Override",

			Enum::Retire => "Retire",

			Enum::Rollback => "Rollback",

			Enum::Relay => "Relay",
		}
	}
}
