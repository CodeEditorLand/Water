//! # Extension: the procedural reverse-probe VS Code extension
//!
//! ## Contract
//!
//! - Builds a runnable VS Code extension from `Extension.ts` (Rest-compiled via
//!   `Compile::Probe!`), a Water `Dictionary.json` and `Policy.json`.
//! - The extension fuzzes the whole declared surface (fuzzy find over the
//!   dictionary, generated argument samples, timeout-bounded calls) with
//!   per-strategy maps (`FuzzSkip`, `Fuzzable`, `Mock`, `Sandbox`) generated
//!   from `Policy.json` into `FuzzSkip.json`, and reports through the probe
//!   when present.
//! - `Synthetic` extends that base with schema-derived
//!   `languages.register*Provider` call sites and contributions generated from
//!   `Schema::Schema::Shape::Model::Struct`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Build`, `Extension` and
//!   `Synthetic` own the implementation.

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

/// The provenance producer stamped on every generated extension file.
pub const Producer:&str = "Water Extension";

pub mod Build;

/// The parser tree and the dispatch.
pub mod CLI;

pub mod Extension;

pub mod Synthetic;
