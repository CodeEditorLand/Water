//! # ResearchKeys::Test::Keys: generator determinism, counts and refusals
//!
//! ## Contract
//!
//! - `Keys_Deterministic_And_Counts`: proves the real `Target` ledgers yield
//!   one sorted deterministic row set with the exact kind counts and research
//!   provenance/gate on every row.
//! - `Write_Matches_Checked_In_Fixture`: proves the typed `Keys.rs` fixture is
//!   byte-identical across runs, matches the checked-in research fixture and
//!   carries the generated rows; `Write` emits no `Keys.json`.
//! - `Refuses_Missing_And_Malformed_Ledgers`: proves missing and malformed
//!   ledgers are refused with `Ledger_Missing` / `Ledger_Malformed`.
//!
//! ## Limits
//!
//! - Reads the existing Water `Target` ledgers; it does not parse VS Code
//!   TypeScript or run the live harness.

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

#[path = "Keys/Generator.rs"]
pub mod Generator;

#[path = "Keys/Refuse.rs"]
pub mod Refuse;

#[path = "Keys/Support.rs"]
mod Support;
