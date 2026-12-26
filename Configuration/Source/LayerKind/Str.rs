//! # LibraryWater::LayerKind::Str: stable layer kind name
//!
//! ## Contract
//!
//! - `Enum::Str(&self) -> &'static str`: returns the variant's PascalCase name.
//!
//! ## Limits
//!
//! - Pure label lookup; it does not parse a kind from text.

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

use super::Enum;
