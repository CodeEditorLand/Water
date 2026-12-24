//! # Policy::Test::Scenario: VS Code test scenario metadata contract
//!
//! ## Contract
//!
//! - `Collects_Suite_And_Test_Literals_With_Skip_And_Only` proves literal
//!   `suite`/`test` titles, template literals without interpolation,
//!   `.skip`/`.only` flags, dynamic-title exclusion and source spans.
//! - `Refuses_Unparsable_Test_File` and `Missing_Test_Root_Is_Empty` prove the
//!   refusal and empty-discovery boundaries.
//! - `Real_Editor_Scenarios_Are_Sorted_And_Spanned` proves the real VS Code
//!   test tree yields sorted, deduplicated rows with exact byte spans.
//! - `Test_Source_Helpers_Compute_Paths_Positions_And_Collapsed_Text` proves
//!   the shared discovery and span helpers.
//!
//! ## Limits
//!
//! - Metadata only: scenarios are parsed, never executed.
//! - Synthetic fixtures cover `.skip`/`.only`; the real VS Code tree has none.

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

#[path = "Scenario/Scenario.rs"]
pub mod Scenario;

#[path = "Scenario/Source.rs"]
pub mod Source;

#[path = "Scenario/Support.rs"]
mod Support;
