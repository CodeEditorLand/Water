//! # WaterCoverage::Library: the coverage ledger crate root
//!
//! ## What this is
//!
//! The coverage ledger lifted out of the Water Element so it builds on its own:
//! reads the parsed VS Code schema (`schema.json`, or parses the Editor via
//! `WaterSchema`) union `dictionary.json` surfaces, the emitted Mountain map
//! rows (`maps/Mountain.json`) and the generated artifacts
//! (`Generated/Water/**`), plus optional observed events (`Harness/events.json`
//! else `events.json`) or tile receipts (`tiles/**/*.json`) normalized
//! schema-first, then writes `<WaterDir>/coverage.json` with counts and sorted
//! gap lists. Water re-exports it through its own dependency as
//! `WaterCoverage::Coverage`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Coverage` owns the
//!   refusals (missing schema source, missing map, malformed JSON).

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

pub use Hosted::{File, JSON, Walk};

pub mod Coverage;
