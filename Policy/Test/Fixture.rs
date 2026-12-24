//! Fixture tests: synthetic Editor tree, wrapper chain, observed stack,
//! permutation invariance and malformed events refusal.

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

#[path = "Fixture/Classification.rs"]
pub mod Classification;

#[path = "Fixture/Corroborate.rs"]
pub mod Corroborate;

#[path = "Fixture/Support.rs"]
mod Support;
