//! # Addon: the probe as a napi-rs addon (`probe.node`)
//!
//! ## Contract
//!
//! - `MUST` expose the category modules `Napi` (`Array`, `Call`, `Check`,
//!   `Int`, `NewObject`, `Property`, `Set`, `Text`), `Exports` (`Exports`,
//!   `Install`), `Store` (`Drain`, `Flush`, `Ledger`, `Open`, `Record`) and
//!   `Probe` (`Arm`, `DlInfo`, `Libuv`, `Native`, `Path`, `Probe`).
//! - `MUST` compile as a `cdylib` napi-rs addon whose module exports hook is
//!   `Exports::Exports::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: module root; each child owns its napi helper,
//!   export, or durable-store operation.
//! - `Exports::Install` owns the refusal of a host lacking
//!   `process.getBuiltinModule` or `vm.runInThisContext`; this file does not
//!   enforce it.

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

/// Module exports hook and native surface installation.
pub mod Exports;

/// napi value helpers.
pub mod Napi;

/// Probe bootstrap, switch, native hook sink and libuv snapshot.
pub mod Probe;

/// Process-wide durable event store operations.
pub mod Store;
