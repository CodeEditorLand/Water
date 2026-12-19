//! # Events: the probe's in-memory event store and parameters
//!
//! ## Contract
//!
//! - Declares the pure-Rust event store: the `Row` record, the ring-bounded
//!   in-memory `Store` (`Push`, `Take`, `MaxEvents`), the durable
//!   `Durable::Store` ledger (bbtree tables over an append-only journal), the
//!   `Live` socket line protocol, the `Parameters` derived from the
//!   environment, and `Serialize` (JSON array text).
//! - MUST remain independent of the napi addon; the addon is a thin shell over
//!   this crate.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Armed`, `Durable`, `Live`,
//!   `MaxEvents`, `Parameters`, `Push`, `Row`, `Serialize`, `Store` and `Take`
//!   own the implementation.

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

pub mod Armed;

pub mod Durable;

pub mod Live;

pub mod MaxEvents;

pub mod Parameters;

pub mod Push;

pub mod Row;

pub mod Serialize;

pub mod Store;

pub mod Take;
