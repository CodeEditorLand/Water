//! Policy tests: real Editor counts, exact classifications, determinism,
//! refusals.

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

#[path = "Policy/Counts.rs"]
pub mod Counts;

#[path = "Policy/Routes.rs"]
pub mod Routes;

#[path = "Policy/Output.rs"]
pub mod Output;

#[path = "Policy/Refuse.rs"]
pub mod Refuse;

#[path = "Policy/Support.rs"]
mod Support;
