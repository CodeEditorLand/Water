//! # Water::State: tile state machine states
//!
//! ## What this is
//!
//! The states of a Tile: Unbound, Observed, Bound, Active, Retired, Rollback,
//! Proposed, Rejected, Blocked, Canary, Partial, Shadow, Stale, Quarantined,
//! Pinned, Archived. `Wafer::Transition` owns the transitions.
//!
//! ## What it refuses
//!
//! - An unknown state string: `From` returns `None`.

/// Tile state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	Unbound,

	Observed,

	Bound,

	Active,

	Retired,

	Rollback,

	Proposed,

	Rejected,

	Blocked,

	Canary,

	Partial,

	Shadow,

	Stale,

	Quarantined,

	Pinned,

	Archived,
}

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

	/// Parses a state string.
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
