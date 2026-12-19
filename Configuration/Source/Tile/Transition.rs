//! # Tile::Transition: the tile state machine
//!
//! ## What this is
//!
//! Transitions on a Tile: `gap→Proposed`, `Proposed→Bound|Rejected|Blocked`,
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
pub fn Digest_Of(Tile:&crate::Tile::Struct) -> String {
	crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
		Tile.ID,
		Tile.Route,
		Tile.Surface,
		Tile.Provider,
		Tile.Handler,
		Tile.To,
		Tile.Via,
		Tile.State.Str(),
		Tile.Owner,
		Tile.Depth
	))
}

/// Applies `Event` to `Tile`, returning the next tile.
pub fn Fn(
	Tile:&crate::Tile::Struct,
	Event:&str,
	Why:&str,
) -> Result<crate::Tile::Struct, String> {
	use crate::State::Enum as S;

	let Next = match (Tile.State, Event) {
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
			return Err(format!("Refused: {} --{}-->", Tile.State.Str(), Event));
		},
	};

	let mut NextTile = Tile.clone();
	NextTile.State = Next;
	NextTile.Evidence.push(format!("{}:{}", Event, Why));
	NextTile.Digest = Digest_Of(&NextTile);

	Ok(NextTile)
}
