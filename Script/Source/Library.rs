//! # Script: the injected scripts, separate .ts files compiled by Rest
//!
//! ## What this is
//!
//! Every JavaScript expression Water injects into a target lives in its own
//! `.ts` file under `Script/<Name>/<Name>.ts`, compiled by Rest at build time
//! through `Compile::Probe!` (Rest as a library) into `Attach::Text` and
//! `Drain::Text`. Shock only supplies the JSON parameters.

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

pub mod Attach;

pub mod Call;

pub mod Drain;
