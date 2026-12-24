//! # Flow::Test::Promotion: explicit ProductTile promotion contract
//!
//! ## Contract
//!
//! - Builds a temporary target fixture, generates `Corroboration.json` and
//!   `RouteState.json`, then runs `Promotion::Fn`.
//! - Proves corroborated rows are promoted to `ProductTile` with `Product:
//!   true`, `Gate: true`, `Corroborated: true` and `From: "Corroborated"`,
//!   `states`/`counts` are recomputed, `promotions` records the transition and
//!   the ledger passes `RouteState::Check::Fn`.
//! - Proves promotion is idempotent for already-promoted rows.
//! - Proves promotion refuses a missing `Corroboration.json`, a red
//!   `Coverage::Coverage::Gate::Check::Fn` route gate, a `DriverCandidate`
//!   corroboration row and a non-independent corroboration row.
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

#[path = "Promotion/Promotion.rs"]
pub mod Promotion;

#[path = "Promotion/Refuse.rs"]
pub mod Refuse;

#[path = "Promotion/Support.rs"]
mod Support;
