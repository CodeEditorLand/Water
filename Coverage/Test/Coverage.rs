//! # Coverage::Test::Coverage: coverage ledger contract
//!
//! ## Contract
//!
//! - Fixture-based tests over temporary Water directories: declared schema
//!   fields/methods union dictionary surfaces, emitted map rows and generated
//!   artifacts, observed normalized events (`Harness`/root) or tile receipts,
//!   sorted gap lists, deterministic output, Editor parsing through `Schema`
//!   when `Schema.json` is absent, optional `Unobservable.json` classification
//!   rows (`{Surface, Witness}`) moving surfaces out of `route/gap`, and the
//!   `Policy.json` coverage gate (`route/policyMissing` fails `Check` when
//!   incomplete and passes when complete).
//! - `MUST` fail when a count, list, ordering or output byte drifts between
//!   runs (mechanism: `assert_eq!`/`assert!` panics).
//!
//! ## Limits
//!
//! - Runs against synthetic temporary fixtures only; it does not read a real
//!   vendored Editor tree or run pnpm.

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

#[path = "Coverage/Counts.rs"]
pub mod Counts;

#[path = "Coverage/Route.rs"]
pub mod Route;

#[path = "Coverage/Support.rs"]
mod Support;
