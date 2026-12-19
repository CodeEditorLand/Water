//! # ExamplePassthrough: record then pass through (and mock)
//!
//! ## What this is
//!
//! Two probes over one struct (`Call::Struct`): a real upstream and a mock
//! upstream. Each call records an `Event` and passes the value through; Water
//! promotes `Example/*` with the `passthrough` rule and produces `Tile` rows
//! with `Provider: "Passthrough"`. The example observes itself too.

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

pub mod Call;

pub mod Pass;

pub mod Run;
