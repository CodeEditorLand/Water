//! # LibraryWater::State::Str: stable state name
//!
//! ## Contract
//!
//! - `Enum::Str(&self) -> &'static str`: returns the variant's PascalCase name.
//!
//! ## Limits
//!
//! - Pure label lookup; it does not parse state strings.

impl Enum {

	/// Stable string form used in rows and reports.
	pub fn Str(&self) -> &'static str {
		match self {
			Enum::Unbound => "Unbound",

			Enum::Observed => "Observed",

			Enum::Bound => "Bound",

			Enum::Active => "Active",

			Enum::Retired => "Retired",

			Enum::Rollback => "Rollback",

			Enum::Proposed => "Proposed",

			Enum::Rejected => "Rejected",

			Enum::Blocked => "Blocked",

			Enum::Canary => "Canary",

			Enum::Partial => "Partial",

			Enum::Shadow => "Shadow",

			Enum::Stale => "Stale",

			Enum::Quarantined => "Quarantined",

			Enum::Pinned => "Pinned",

			Enum::Archived => "Archived",
		}
	}
}

use super::Enum;
