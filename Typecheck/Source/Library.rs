//! # Typecheck::Library: the tsrs type-check crate root
//!
//! ## Contract
//!
//! - Declares the `Typecheck` module; Water re-exports the crate as
//!   `Water::Typecheck`.
//! - `MUST` build as a standalone crate: runs tsrs in-process against a
//!   directory's `tsconfig.json`, collects diagnostics through the system's
//!   `diagnostic_sink`, and writes structured diagnostics to
//!   `<dir>/diagnostics.json` (`Check::Fn` returns the report; `Fn::Fn` keeps
//!   the original CLI signature).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Typecheck` owns the contract and
//!   refusals.
//! - `Crate root:` declares the module only.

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

/// In-process tsrs type-checking library.
pub mod Typecheck;
