//! # Flow::Library: the fixpoint flow and selfcheck crate root
//!
//! ## Contract
//!
//! - Declares the `Flow` crate's three owners: `Flow` (the two-way fixpoint
//!   over a Water directory: each pass runs schema -> surface -> emit ->
//!   coverage -> reverse -> parity -> optional live harness, then digests the
//!   present `Schema.json`, `Policy.json`, `Coverage.json`, `Reverse.json`,
//!   `Parity.json` and `Harness/Events.json`, stops when the digest repeats or
//!   the pass cap is reached, and writes `<WaterDir>/Flow.json`), `RouteState`
//!   (the R2P2 route-state ledger/switch that reads the `Coverage.json` route
//!   partition, `Policy.json` and optional `Unobservable.json` /
//!   `Corroboration.json`, maps independent agreeing observed rows to
//!   `Corroborated` and disagreeing rows to `Gap`/`Disagreement`, writes
//!   deterministic `RouteState.json`, validates `Promote`/`Demote` transitions
//!   and corroboration evidence/counts, and gates product rows),
//!   `Corroboration` (the deterministic generator that maps every
//!   route-observed surface with a Policy witness to a `Corroboration.json` row
//!   `{Surface, Sources, Independent, Agree, Witness}` and validates existing
//!   rows) and `Promotion` (the explicit path that requires a green
//!   `Coverage::Coverage::Gate::Check::Fn`, promotes corroborated rows through
//!   `RouteState::Switch::Promote::Fn(..., ProductTile, true, true)`, writes
//!   `Product:true`/`Gate:true`/`From` and rewrites/validates
//!   `RouteState.json`), plus `Selfcheck` (the gate sweep that runs coverage,
//!   the hard route partition gate, the `RouteState::Check::Fn` ledger gate,
//!   reverse/parity, proves reverse and parity are byte-deterministic across
//!   two runs, gates emitted identifiers against the schema/dictionary, proves
//!   fixture round-trip and determinism, checks `Policy.json` and `receipts/`
//!   exist, and writes `<WaterDir>/Selfcheck.json`).
//! - `MUST` keep the host helpers reachable at the crate root: re-exports
//!   `Hosted::File`, `Hosted::JSON` and `Hosted::Walk`.
//! - Refuses nothing at this level: `Flow`, `RouteState` and `Selfcheck` own
//!   the refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Flow::Flow` owns the fixpoint,
//!   `Flow::Selfcheck` owns the gate sweep, `Flow::Corroboration` owns the
//!   corroboration ledger and `Flow::Promotion` owns explicit promotion.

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

pub mod Corroboration;

pub mod Flow;

pub mod Promotion;

pub mod RouteRecord;

pub mod RouteState;

pub mod Selfcheck;
