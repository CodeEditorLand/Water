//! # Addon: the probe as a napi-rs addon (`probe.node`)
//!
//! ## What this is
//!
//! One file per concept: `DlInfo`/`Path` (addon path), `Check`, `Property`,
//! `Set`, `Call`, `Text`, `Int`, `NewObject`, `Array` (napi helpers), `Install`
//! (sets `__WaterNative`, `__WaterParams`, `__WATER_PROBE_PATH__`, opens the
//! durable store from `WATER_EVENTS_STORE`, runs `Probe::Bootstrap`),
//! `Ledger` (the process's durable `Events::Durable::Store` handle),
//! `Record` and `Drain` (napi exports over the `Events` store), `Open` and
//! `Flush` (napi exports for the durable store), `Exports` (`#[module_exports]`),
//! `Probe` (`Compile::Probe!("Probe.ts")`).
//!
//! ## What it refuses
//!
//! - A host without `process.getBuiltinModule` or `vm.runInThisContext`: the
//!   install returns a napi error and the addon refuses to load.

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

pub mod Arm;

pub mod Array;

pub mod Call;

pub mod Check;

pub mod DlInfo;

pub mod Drain;

pub mod Exports;

pub mod Flush;

pub mod Install;

pub mod Int;

pub mod Ledger;

pub mod NewObject;

pub mod Open;

pub mod Path;

pub mod Probe;

pub mod Property;

pub mod Record;

pub mod Set;

pub mod Text;
