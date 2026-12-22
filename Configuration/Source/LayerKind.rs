//! # LibraryWater::LayerKind: middleware kinds
//!
//! ## Contract
//!
//! - `Enum`: closed set of six layer kinds: `Middleware`, `Guard`, `Override`,
//!   `Retire`, `Rollback`, `Relay`.
//! - `Str(&self) -> &'static str`: returns the variant's PascalCase name.
//! - Refuses nothing at this level: closed enum with an exhaustive `match`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Does not define the runtime behaviour of each kind; `Layer::Chain` only
//!   orders layers and prints `Str`.
//! - Does not parse a kind from text.

/// Layer kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// Observes, mutates, traces or caches the call.
	Middleware,

	/// Refuses the call.
	Guard,

	/// Replaces the provider by condition.
	Override,

	/// Typed no-op or `Upstream` retirement.
	Retire,

	/// Reverts the provider on failure.
	Rollback,

	/// Follows `To`/`Via` to another port.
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
