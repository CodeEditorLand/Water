//! # Events::Test::Events: durable ledger, cursor, determinism and fallback
//!
//! ## Contract
//!
//! - Covers the durable journal store: `Store::Open`, `Register`, `Append`,
//!   `Rows_Since`, `Take_Since`, `Drain`, `Cursor`, `Count`, `Count_All`,
//!   `Sessions` and `Export`, deterministic export across reopen, cursor and
//!   sequence continuation on reopen, torn-tail recovery, and the
//!   `Session_Unknown` refusal on `Append`.
//! - Covers `Ledger::Durable::Path::Fn`: `WATER_EVENTS_STORE` wins, otherwise
//!   `<WaterDir>/Harness/Events.redb`.
//! - Covers the in-memory ring fallback (`Ring::Armed::Set::Fn`/`Get::Fn`, `Ring::Push::Fn`,
//!   `Ring::Take::Fn`, `Record::Serialize::Fn`) and the `Live` line codec round-trip with its
//!   `not-json` refusal.
//! - `MUST` fail the test when a rule does not hold (mechanism: `assert!` /
//!   `assert_eq!`).
//!
//! ## Limits
//!
//! - Does not exercise the live socket path (`Live::Send`) or a real probe
//!   process.
//! - The default-path test is skipped when `WATER_EVENTS_STORE` is set in the
//!   environment.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Events/Store.rs"]
pub mod Store;

#[path = "Events/Path.rs"]
pub mod Path;

#[path = "Events/Ring.rs"]
pub mod Ring;

#[path = "Events/Support.rs"]
mod Support;
