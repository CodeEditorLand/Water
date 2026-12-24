//! # Flow::Test::RouteRecord: build-organization Routes.json coverage contract
//!
//! ## Contract
//!
//! - Proves `RouteRecord::Fn` writes `Routes.json` with all named routes, the
//!   full four-dimension combination grid (valid and invalid rows with exact
//!   `Invalid_Route: <Field>=...` reasons), all Mountain profiles and all
//!   overlays; counts are derived from the generator-emitted
//!   `Emit/Summary.json` manifest instead of hardcoded raw counts, and no
//!   configuration is dropped.
//! - Proves rows are sorted by `ID`, unique, and deterministic across repeated
//!   calls and distinct directories.
//! - Proves the target marker resolver writes under `Target/` when markers live
//!   there.
//! - Proves the explicit profile/overlay tables match
//!   `Mountain/Configuration/Source/Route.rs` when the sibling tree is present.
//!
//! ## Limits
//!
//! - Fixture tests over temporary directories; they do not run against the real
//!   `Target/` tree.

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

#[path = "RouteRecord/RouteRecord.rs"]
pub mod RouteRecord;

#[path = "RouteRecord/Tables.rs"]
pub mod Tables;

#[path = "RouteRecord/Support.rs"]
mod Support;
