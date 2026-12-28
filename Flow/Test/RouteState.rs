//! # Flow::Test::RouteState: R2P2 route-state ledger and switch contract
//!
//! ## Contract
//!
//! - Builds a temporary target directory with `Coverage.json` route,
//!   `Policy.json` surfaces and `Unobservable.json` witnesses.
//! - Proves the initial state mapping: observed -> `Observed`, policySkipped /
//!   unobservable / control -> `Classified`, gap -> `Gap`, Policy-only rows ->
//!   `DriverCandidate`, with zero `Corroborated` / `ProductTile`.
//! - Proves `RouteState::Switch::Promote::Fn` allows the valid chain, refuses
//!   `DriverCandidate -> ProductTile`, and refuses `ProductTile` without
//!   corroboration or gate; `RouteState::Switch::Demote::Fn` returns rows to
//!   `Gap`.
//! - Proves `RouteState.json` is byte-deterministic across runs and
//!   directories, and `RouteState::Check::Fn` accepts the ledger while refusing
//!   illegal product rows.
//! - Proves optional `Unobservable.json` / `Policy.json` absence, `Target/`
//!   resolution and missing `Coverage.json` refusal.
//! - Proves rerunning `RouteState::Fn::Fn` after an explicit promotion
//!   preserves valid promoted `ProductTile` rows and promotion history without
//!   promoting unpromoted rows, and refuses `ProductTile_Corroboration_Lost`
//!   without rewriting the ledger when corroboration, independence, agreement
//!   or the route gap check no longer holds.
//! - Proves the build-organization route section: explicit `Policy.json`
//!   `routes` and the canonical `RouteRecord` fallback map valid named routes
//!   to `ProductTile`, valid combinations/profiles/overlays to
//!   `DriverCandidate`, and gated/invalid rows to `Classified`; `routeCounts`
//!   records `4` / `172` / `999` of the route total owned by the typed
//!   `Policy::RouteRecord::Rows`, and the combination/profile/overlay counts
//!   are read from the same owner; `Check` validates the route section; and
//!   rebuilding preserves promoted surface `ProductTile` rows (including the
//!   real `Target` ledger's `402` when present).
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

#[path = "RouteState/State.rs"]
pub mod State;

#[path = "RouteState/Switch.rs"]
pub mod Switch;

#[path = "RouteState/Check.rs"]
pub mod Check;

#[path = "RouteState/Corroboration.rs"]
pub mod Corroboration;

#[path = "RouteState/Inputs.rs"]
pub mod Inputs;

#[path = "RouteState/RouteSection.rs"]
pub mod RouteSection;

#[path = "RouteState/Support.rs"]
mod Support;
