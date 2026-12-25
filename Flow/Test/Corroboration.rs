//! # Flow::Test::Corroboration: corroboration ledger generator contract
//!
//! ## Contract
//!
//! - Builds a temporary target directory with `Coverage.json` route,
//!   `Policy.json` surfaces and `Harness/Events.json`.
//! - Proves `Corroboration::Fn::Fn` emits one row per route-observed surface
//!   with a Policy witness: `Sources` `["Harness/Events.json","Policy.json"]`,
//!   `Independent`/`Agree` true and the Policy `Reason` (or first `Evidence`
//!   entry) as `Witness`.
//! - Proves route-observed surfaces without a Policy row are left
//!   uncorroborated, missing `Policy.json` yields an empty array, and the
//!   ledger is byte-deterministic across runs and directories.
//! - Proves `RouteState::Fn::Fn` consumes the generated ledger into
//!   `Corroborated` rows without automatic `ProductTile` promotion.
//! - Proves missing `Coverage.json` and missing events are refused.
//!
//! ## Limits
//!
//! - Fixture tests over temporary directories; they do not run against the real
//!   `Target/` tree.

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

#[path = "Corroboration/Generator.rs"]
pub mod Generator;

#[path = "Corroboration/Sources.rs"]
pub mod Sources;

#[path = "Corroboration/Support.rs"]
mod Support;
