//! # LibraryWater::State: tile state machine states
//!
//! ## Contract
//!
//! - `Enum`: closed set of sixteen tile states: `Unbound`, `Observed`, `Bound`,
//!   `Active`, `Retired`, `Rollback`, `Proposed`, `Rejected`, `Blocked`,
//!   `Canary`, `Partial`, `Shadow`, `Stale`, `Quarantined`, `Pinned`,
//!   `Archived`.
//! - `Str(&self) -> &'static str`: returns the variant's PascalCase name.
//! - `From(Text:&str) -> Option<Enum>`: parses an exact state name, returning
//!   `None` for any other string.
//! - Refuses an unknown state string with `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not define or validate transitions; `Wafer::Transition` owns the
//!   state machine.
//! - Parsing is exact and case-sensitive; no serde implementation lives here.

/// Tile state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// Initial state of a new Wafer; not yet observed or bound.
	Unbound,

	/// Port observed by the loop.
	Observed,

	/// Bound to a provider after admission.
	Bound,

	/// Promoted and live.
	Active,

	/// Retired from active service.
	Retired,

	/// Rolled back; can be activated again.
	Rollback,

	/// Proposed for admission.
	Proposed,

	/// Rejected during admission.
	Rejected,

	/// Blocked during admission; can still be admitted.
	Blocked,

	/// Canary stage before activation.
	Canary,

	/// Partially implemented; can be activated.
	Partial,

	/// Shadow state of an active tile.
	Shadow,

	/// Stale active tile; can be re-observed.
	Stale,

	/// Quarantined active tile; can be rolled back or reactivated.
	Quarantined,

	/// Pinned active tile; can be retired.
	Pinned,

	/// Archived after retirement.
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
