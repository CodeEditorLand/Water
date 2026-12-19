//! # Coverage::Library: the coverage ledger crate root
//!
//! ## Contract
//!
//! - Declares the `Coverage` module and re-exports `Hosted::{File, JSON,
//!   Walk}`.
//! - `MUST` build as a standalone crate: `Coverage::Fn` reads `schema.json` (or
//!   parses the Editor via `Schema`) union `dictionary.json`,
//!   `maps/Mountain.json`, `Generated/Water/**`, optional observed events
//!   (`Harness/events.json` else `events.json`) or tile receipts
//!   (`tiles/**/*.json`), and writes `<WaterDir>/coverage.json`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Coverage` owns the refusals
//!   (missing schema source, missing dictionary/map, malformed JSON).
//! - It is a standalone crate dependency; Water's Configuration binary calls it
//!   as `Coverage::Coverage::Fn`.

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
