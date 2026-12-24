//! # Emit::Test::Route: route-table emission, refusal and determinism
//!
//! ## Contract
//!
//! - Proves `Emit::Fn` emits Mountain's
//!   `Configuration/Generated/Water/Route.rs` and the Water ledger
//!   `Summary.json` when `RouteState.json` carries a `routes` section: only
//!   `Valid` rows in `ProductTile` or `DriverCandidate` state become `ROUTES`
//!   rows sorted by `ID`, invalid combination reasons become sorted
//!   `INVARIANTS`, counts match the ledger, `DIGEST` is 64 hex, `Find(ID)` is
//!   emitted and `Module.rs` indexes `Route`; `Summary.json` carries the route
//!   summary counts and the reverse artifact list derived from the reverse pass
//!   output (`Reverse.json`), pinned to the 7 checked-in `Emit/Summary.json`
//!   paths.
//! - Proves an absent `routes` section emits no `Route.rs` or `Summary.json`
//!   and keeps the existing emitted file count unchanged.
//! - Proves `Summary::Reverse_Artifacts` reads `Reverse.json` `artifacts`
//!   first, falls back to the sorted generated `.rs` stubs, and returns an
//!   empty list when no reverse output exists.
//! - Proves malformed route rows, a non-array `routes` section, a `ProductTile`
//!   row whose status is not `Valid` and a `routes` section with no
//!   product/valid rows are refused before any write.
//! - Proves `Route.rs` bytes and digest are deterministic across input row
//!   order and change when route evidence changes.
//!
//! ## Limits
//!
//! - Fixture-based tests over temporary directories and a local `rustc` compile
//!   of the generated tree; they do not read the real Mountain tree.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

#[path = "Route/Route.rs"]
pub mod Route;
#[path = "Route/Support.rs"]
pub mod Support;
