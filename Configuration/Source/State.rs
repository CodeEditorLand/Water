//! # LibraryWater::State: tile state machine states
//!
//! ## Contract
//!
//! - `Enum`: closed set of sixteen tile states: `Unbound`, `Observed`, `Bound`,
//!   `Active`, `Retired`, `Rollback`, `Proposed`, `Rejected`, `Blocked`,
//!   `Canary`, `Partial`, `Shadow`, `Stale`, `Quarantined`, `Pinned`,
//!   `Archived`.
//! - `Str::Fn(&self) -> &'static str`: returns the variant's PascalCase name.
//! - `From::Fn(Text:&str) -> Option<Enum>`: parses an exact state name,
//!   returning `None` for any other string.
//! - Refuses an unknown state string with `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not define or validate transitions; `Wafer::Transition` owns the
//!   state machine.
//! - Parsing is exact and case-sensitive; no serde implementation lives here.

#[path = "State/From.rs"]
pub mod From;

#[path = "State/Str.rs"]
pub mod Str;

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
