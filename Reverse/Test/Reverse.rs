//! # Reverse::Test::Reverse: reverse pass contract
//!
//! ## Contract
//!
//! - Fixture-based tests over temporary Water directories: exact 1:1 observed
//!   `Port` normalization against the schema union dictionary (dictionary
//!   aliases of schema callable methods deduplicated and counted as `aliases`),
//!   the drained Harness events shape and the root `Events.json` shape,
//!   dictionary-only surfaces, unmatched gap rows, per-surface status,
//!   `Reverse.json` shape, deterministic output, Mountain-side stub validity,
//!   stale-artifact cleanup and naming-gate refusal.
//! - `MUST` fail when any count, list, ordering, artifact byte or status drifts
//!   between runs, or when an emitted identifier is absent from the schema
//!   (mechanism: `assert_eq!`/`assert!` panics).
//! - Proves the reverse artifact paths and counts match the generator-emitted
//!   `Emit/Summary.json` manifest instead of a hardcoded artifact list.
//!
//! ## Limits
//!
//! - Uses a synthetic five-surface schema model and temporary directories; the
//!   vendored Editor files are not read.
//! - `Reverse.json` counts and stub bytes are asserted against the fixture
//!   model; changing the fixture requires updating them.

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

#[path = "Reverse/Normalize.rs"]
pub mod Normalize;

#[path = "Reverse/Dictionary.rs"]
pub mod Dictionary;

#[path = "Reverse/Events.rs"]
pub mod Events;

#[path = "Reverse/Artifacts.rs"]
pub mod Artifacts;

#[path = "Reverse/Gate.rs"]
pub mod Gate;

#[path = "Reverse/Refuse.rs"]
pub mod Refuse;

#[path = "Reverse/Support.rs"]
mod Support;
