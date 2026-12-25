//! # Events: the probe's in-memory event store and parameters
//!
//! ## Contract
//!
//! - Declares the pure-Rust event store: the `Record::Row` record, the
//!   ring-bounded in-memory store (`Ring::{Push, Take, MaxEvents}::Fn`), the
//!   durable ledger (`Ledger::Durable` bbtree tables over an append-only
//!   journal), the `Socket::Live` line protocol, the `Parameters` derived from
//!   the environment, and `Record::Serialize` (JSON array text).
//! - MUST remain independent of the napi addon; the addon is a thin shell over
//!   this crate.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Ledger`, `Parameters`, `Record`,
//!   `Ring` and `Socket` own the implementation.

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

/// Durable event ledger over an append-only journal.
pub mod Ledger;

/// Environment-derived probe parameters.
pub mod Parameters;

/// Event row shape and JSON serialization.
pub mod Record;

/// In-memory event ring and probe switch.
pub mod Ring;

/// Best-effort live socket line protocol.
pub mod Socket;
