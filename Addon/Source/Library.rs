//! # Addon: the probe as a napi-rs addon (`probe.node`)
//!
//! ## Contract
//!
//! - `MUST` expose the child modules `Arm`, `Array`, `Call`, `Check`, `DlInfo`,
//!   `Drain`, `Exports`, `Flush`, `Install`, `Int`, `Ledger`, `Libuv`,
//!   `Native`, `NewObject`, `Open`, `Path`, `Probe`, `Property`, `Record`,
//!   `Set`, and `Text`.
//! - `MUST` compile as a `cdylib` napi-rs addon whose module exports hook is
//!   `Exports::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: module root; each child owns its napi helper,
//!   export, or durable-store operation.
//! - `Install` owns the refusal of a host lacking `process.getBuiltinModule` or
//!   `vm.runInThisContext`; this file does not enforce it.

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

/// Arms or reads the probe switch.
pub mod Arm;

/// Builds a JS array of strings.
pub mod Array;

/// Calls a JS function.
pub mod Call;

/// Translates a napi status into a result.
pub mod Check;

/// Resolves a symbol's loaded image path (`dladdr` on Unix, the module handle
/// on Windows).
pub mod DlInfo;

/// Drains recorded events as JSON.
pub mod Drain;

/// Module exports hook.
pub mod Exports;

/// Syncs the durable event store.
pub mod Flush;

/// Installs the native surface and probe bootstrap.
pub mod Install;

/// Creates a JS integer value.
pub mod Int;

/// Process-wide durable store handle.
pub mod Ledger;

/// Bounded libuv handle snapshot and native hook exports.
pub mod Libuv;

/// C-ABI native hook sink.
pub mod Native;

/// Creates a JS object value.
pub mod NewObject;

/// Opens the durable event store.
pub mod Open;

/// Resolves the addon's own path.
pub mod Path;

/// Compiled probe bootstrap.
pub mod Probe;

/// Reads a named JS property.
pub mod Property;

/// Records an observed call.
pub mod Record;

/// Writes a named JS property.
pub mod Set;

/// Creates a JS string value.
pub mod Text;
