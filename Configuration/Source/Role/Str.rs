//! # LibraryWater::Role::Str: stable role name
//!
//! ## Contract
//!
//! - `Enum::Str(&self) -> &'static str`: returns the variant's PascalCase name.
//!
//! ## Limits
//!
//! - Pure label lookup; it does not parse role strings.

impl Enum {

	/// Stable string form used in rows and reports.
	pub fn Str(&self) -> &'static str {
		match self {
			Enum::Surface => "Surface",

			Enum::Boundary => "Boundary",

			Enum::Host => "Host",

			Enum::Capability => "Capability",
		}
	}
}

use super::Enum;
