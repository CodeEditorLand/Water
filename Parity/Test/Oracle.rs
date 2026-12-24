//! # Parity::Test::Oracle: bounded VS Code test-suite oracle contract
//!
//! ## Contract
//!
//! - `Oracle_Writes_Deterministic_Metadata_Receipt` proves counts, sources,
//!   scenarios, corroboration, absent diagnostics, optional digests, the
//!   bounded `policy` contract, the explicit `gap.feasible:false` and
//!   byte-identical `Oracle.json` / `receipts/Oracle.json` across runs.
//! - `Oracle_Summarizes_Diagnostics_And_Optional_Digests` proves the bounded
//!   64-row diagnostics summary, present digests and optional input digests
//!   including `Parity.json`.
//! - `Oracle_Refuses_Missing_Editor_And_Malformed_Diagnostics` proves the
//!   refusal boundary.
//! - `Oracle_Records_Bounded_Execution_Receipt` proves an optional
//!   `OracleExecution.json` becomes the `execution` summary,
//!   `counts.executed*`, `digests.execution` and the bounded `gap`
//!   (`feasible:true`, `bounded:true`, `fullSuite:false`).
//! - `Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete` proves a
//!   `status:full` receipt that does not cover all parsed files/suites/tests
//!   cannot claim `gap.fullSuite:true`.
//! - `Oracle_Accepts_Complete_Full_Suite_Receipt` proves a `status:full`
//!   receipt covering every parsed file/suite/test with zero failures turns the
//!   gap into `fullSuite:true` / `bounded:false`.
//! - `Oracle_Refuses_Malformed_Execution_Receipt` proves malformed or
//!   count-inconsistent execution receipts refuse without writing outputs.
//!
//! ## Limits
//!
//! - Synthetic Editor fixture only; the real Editor is exercised by the `Water
//!   Oracle` verb, not this test.
//! - The oracle never executes the VS Code mocha suite itself; it only reads a
//!   bounded-run receipt written by an external runner.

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

#[path = "Oracle/Oracle.rs"]
pub mod Oracle;

#[path = "Oracle/Refuse.rs"]
pub mod Refuse;

#[path = "Oracle/Support.rs"]
mod Support;
