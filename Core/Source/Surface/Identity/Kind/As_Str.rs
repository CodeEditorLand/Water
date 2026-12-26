//! # Core::Surface::Identity::Kind::As_Str: stable kind label
//!
//! ## Contract
//!
//! - `Enum::As_Str(self) -> &'static str`: returns `"callable"` for
//!   `Kind::Callable` and `"field"` for `Kind::Field`.
//!
//! ## Limits
//!
//! - Pure label lookup; it does not parse labels back.

impl Enum {

	/// Stable lowercase label for reports.
	pub fn As_Str(self) -> &'static str {
		match self {
			Enum::Callable => "callable",

			Enum::Field => "field",
		}
	}
}

use super::Enum;
