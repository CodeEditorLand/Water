//! # Wafer::Transition: the chip state machine
//!
//! ## What this is
//!
//! Transitions on a Wafer: `gap→Proposed`, `Proposed→Bound|Rejected|Blocked`,
//! `Bound→Canary→Active`, `Observed→Bound→Active`, `Active→Stale→Observed`,
//! `Active→Quarantined→Rollback|Active`, `Active→Pinned`, `Retired→Archived`,
//! `Partial→Active`, `Retired→Rollback→Active`. Every transition appends the
//! event to `Evidence` and re-seals the digest.
//!
//! ## What it refuses
//!
//! - An event that is not legal in the current state: `Refused: <state>
//!   --<event>-->`.

/// Seals a tile row.
pub fn Digest_Of(Wafer:&crate::Wafer::Struct) -> String {
	crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
		Wafer.ID,
		Wafer.Route,
		Wafer.Surface,
		Wafer.Provider,
		Wafer.Handler,
		Wafer.To,
		Wafer.Via,
		Wafer.State.Str(),
		Wafer.Owner,
		Wafer.Depth
	))
}

/// Applies `Event` to `Wafer`, returning the next chip.
pub fn Fn(
	Wafer:&crate::Wafer::Struct,

	Event:&str,

	Why:&str,
) -> Result<crate::Wafer::Struct, String> {
	use crate::State::Enum as S;

	let Next = match (Wafer.State, Event) {
		(S::Unbound, "Admit") => S::Bound,

		(S::Unbound, "Observe") => S::Observed,

		(S::Unbound, "Propose") => S::Proposed,

		(S::Observed, "Bind") => S::Bound,

		(S::Observed, "Reject") => S::Rejected,

		(S::Proposed, "Admit") => S::Bound,

		(S::Proposed, "Reject") => S::Rejected,

		(S::Proposed, "Block") => S::Blocked,

		(S::Blocked, "Admit") => S::Bound,

		(S::Bound, "Activate") => S::Active,

		(S::Bound, "Canary") => S::Canary,

		(S::Bound, "Partial") => S::Partial,

		(S::Canary, "Activate") => S::Active,

		(S::Canary, "Rollback") => S::Rollback,

		(S::Partial, "Activate") => S::Active,

		(S::Active, "Retire") => S::Retired,

		(S::Active, "Rollback") => S::Rollback,

		(S::Active, "Stale") => S::Stale,

		(S::Active, "Quarantine") => S::Quarantined,

		(S::Active, "Pin") => S::Pinned,

		(S::Active, "Shadow") => S::Shadow,

		(S::Stale, "Observe") => S::Observed,

		(S::Quarantined, "Rollback") => S::Rollback,

		(S::Quarantined, "Activate") => S::Active,

		(S::Retired, "Rollback") => S::Rollback,

		(S::Retired, "Archive") => S::Archived,

		(S::Rollback, "Activate") => S::Active,

		(S::Pinned, "Retire") => S::Retired,

		_ => {
			return Err(format!(
				"Refused: {} --{}-->",
				Wafer.State.Str(),
				Event
			));
		},
	};

	let mut NextWafer = Wafer.clone();

	NextWafer.State = Next;

	NextWafer.Evidence.push(format!("{}:{}", Event, Why));

	NextWafer.Digest = Digest_Of(&NextWafer);

	Ok(NextWafer)
}
