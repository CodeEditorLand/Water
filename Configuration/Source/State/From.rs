//! # LibraryWater::State::From: parse a state name
//!
//! ## Contract
//!
//! - `Enum::From(Text:&str) -> Option<Enum>`: parses an exact state name,
//!   returning `None` for any other string.
//!
//! ## Limits
//!
//! - Parsing is exact and case-sensitive; no serde implementation lives here.

impl Enum {

	/// Parses a state string, returning `None` for an unknown name.
	pub fn From(Text:&str) -> Option<Enum> {
		match Text {
			"Unbound" => Some(Enum::Unbound),

			"Observed" => Some(Enum::Observed),

			"Bound" => Some(Enum::Bound),

			"Active" => Some(Enum::Active),

			"Retired" => Some(Enum::Retired),

			"Rollback" => Some(Enum::Rollback),

			"Proposed" => Some(Enum::Proposed),

			"Rejected" => Some(Enum::Rejected),

			"Blocked" => Some(Enum::Blocked),

			"Canary" => Some(Enum::Canary),

			"Partial" => Some(Enum::Partial),

			"Shadow" => Some(Enum::Shadow),

			"Stale" => Some(Enum::Stale),

			"Quarantined" => Some(Enum::Quarantined),

			"Pinned" => Some(Enum::Pinned),

			"Archived" => Some(Enum::Archived),

			_ => None,
		}
	}
}

use super::Enum;
