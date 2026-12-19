//! # Chip::Transition: the chip state machine
//!
//! ## What this is
//!
//! Transitions on a Chip: `gap→Proposed`, `Proposed→Bound|Rejected|Blocked`,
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
pub fn Digest_Of(Chip:&crate::Chip::Struct) -> String {
	crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
		Chip.ID,
		Chip.Route,
		Chip.Surface,
		Chip.Provider,
		Chip.Handler,
		Chip.To,
		Chip.Via,
		Chip.State.Str(),
		Chip.Owner,
		Chip.Depth
	))
}

/// Applies `Event` to `Tile`, returning the next tile.
pub fn Fn(
	Tile:&crate::Chip::Struct,
	Event:&str,
	Why:&str,
) -> Result<crate::Chip::Struct, String> {
	use crate::State::Enum as S;

	let Next = match (Chip.State, Event) {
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
			return Err(format!("Refused: {} --{}-->", Chip.State.Str(), Event));
		},
	};

	let mut NextChip = Chip.clone();
	NextChip.State = Next;
	NextChip.Evidence.push(format!("{}:{}", Event, Why));
	NextChip.Digest = Digest_Of(&NextTile);

	Ok(NextChip)
}
