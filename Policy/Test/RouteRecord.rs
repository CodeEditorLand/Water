//! # Policy::Test::RouteRecord: route/variant coverage in Policy.json
//!
//! ## Contract
//!
//! - Proves `RouteRecord::Rows::Fn` enumerates all named routes, all
//!   four-dimension combinations (valid and invalid), all profiles and all
//!   overlays, sorted by `ID`; counts are derived from the typed
//!   `RouteRecord::Rows` owner and the canonical counts are pinned as typed
//!   constants instead of a checked-in JSON summary.
//! - Proves `RouteRecord::Policy_Rows::Fn` gives every row a non-empty
//!   `Strategy`, `Reason`, `Witness`, `Evidence` and a 64-hex `Digest`.
//! - Proves `Policy::Policy::Fn` writes the `routes` array into `Policy.json`
//!   while keeping the surface total at `550`.
//!
//! ## Limits
//!
//! - One fixture run against the pinned VS Code Editor; deterministic rows are
//!   pure data and do not read the Editor.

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

#[path = "RouteRecord/Policy.rs"]
pub mod Policy;

#[path = "RouteRecord/Support.rs"]
mod Support;
