//! # Wafer::Transition: the chip state machine
//!
//! ## Contract
//!
//! - `Digest_Of(Wafer:&Wafer::Struct) -> String`: seals `ID`, `Route`,
//!   `Surface`, `Provider`, `Handler`, `To`, `Via`, `State`, `Owner` and
//!   `Depth` through `Seal::Fn`.
//! - `Fn(Wafer:&Wafer::Struct, Event:&str, Why:&str) -> Result<Wafer::Struct,
//!   String>`: applies one legal transition, appends `<Event>:<Why>` to
//!   `Evidence` and re-seals `Digest`.
//! - `MUST` allow only these `(state, event) -> next` pairs: `Unbound` +
//!   `Admit`/`Observe`/`Propose` -> `Bound`/`Observed`/`Proposed`; `Observed` +
//!   `Bind`/`Reject` -> `Bound`/`Rejected`; `Proposed` +
//!   `Admit`/`Reject`/`Block` -> `Bound`/`Rejected`/`Blocked`; `Blocked` +
//!   `Admit` -> `Bound`; `Bound` + `Activate`/`Canary`/`Partial` ->
//!   `Active`/`Canary`/`Partial`; `Canary` + `Activate`/`Rollback` ->
//!   `Active`/`Rollback`; `Partial` + `Activate` -> `Active`; `Active` +
//!   `Retire`/`Rollback`/`Stale`/`Quarantine`/`Pin`/`Shadow` ->
//!   `Retired`/`Rollback`/`Stale`/`Quarantined`/`Pinned`/`Shadow`; `Stale` +
//!   `Observe` -> `Observed`; `Quarantined` + `Rollback`/`Activate` ->
//!   `Rollback`/`Active`; `Retired` + `Rollback`/`Archive` ->
//!   `Rollback`/`Archived`; `Rollback` + `Activate` -> `Active`; `Pinned` +
//!   `Retire` -> `Retired`.
//! - Refuses an illegal `(state, event)` pair with `Err("Refused: <state>
//!   --<event>-->")` (mechanism: `match` with `_` arm).
//!
//! ## Limits
//!
//! - `Why` is recorded verbatim in `Evidence` without validation.
//! - `Digest_Of` covers the listed fields only; `Evidence`, `Parent` and `Flow`
//!   are not part of the seal.

/// Seals a Wafer row over its identity, routing, state, owner and depth.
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

/// Applies `Event` to `Wafer`, returning the next Wafer.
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
