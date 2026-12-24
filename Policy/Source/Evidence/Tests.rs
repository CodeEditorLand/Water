//! # Policy::Evidence::Tests: shared single-parse VS Code test-file helpers
//!
//! ## Contract
//!
//! - `For_File(<Text>, <Path>) -> Result<(Vec<Scenario>, Vec<Evidence>),
//!   String>`: parses one test file once with Rest/OXC and collects both
//!   scenario and corroboration rows without relative file paths.
//! - `Scenarios(<Editor>) -> Result<Vec<Scenario>, String>`: scenario rows for
//!   every test file, sorted by file, span start, kind and name and deduped
//!   (the `Scenario::Fn::Fn` contract).
//! - `Evidence(<Editor>) -> Result<Vec<Evidence>, String>`: corroboration rows
//!   for every test file with per-file interactive/mock filtering, sorted and
//!   deduped (the `Corroborate::Fn::Fn` contract).
//! - `Both(<Editor>) -> Result<(Vec<Scenario>, Vec<Evidence>), String>`: both
//!   row sets from one parse per test file, for callers that need both.
//! - Refuses an unreadable or unparsable test file (mechanism: `Result` naming
//!   the file).
//!
//! ## Limits
//!
//! - Discovery and relative paths come from `Test_Source`; files outside
//!   `src/vs/workbench/api/test` are not scanned.
//! - `For_File` always runs both collectors; `Scenarios` and `Evidence` discard
//!   the other row set rather than re-parsing.

pub mod For_File;

pub mod Scenarios;

pub mod Evidence;

pub mod Both;

mod Support;
