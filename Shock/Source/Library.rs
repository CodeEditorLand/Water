//! # Shock::Library: the Shock probe crate root
//!
//! ## Contract
//!
//! - Declares the `Shock` module; Water re-exports it as `Water::Shock`.
//! - `MUST` build as a standalone crate: attaches to a running Node/V8
//!   inspector, loads the probe addon and drains the addon's in-memory events.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Shock` owns the refusals and
//!   the child module list.
//! - `Crate root:` this file declares the module tree and nothing else.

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

/// The probe from the outside: attach, evaluate, call, drain and switch.
pub mod Shock;
