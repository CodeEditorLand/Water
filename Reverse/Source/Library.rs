//! # WaterReverse::Library: the reverse pass crate root
//!
//! ## What this is
//!
//! The reverse pass lifted out of the Water Element so it builds on its own:
//! reads `<WaterDir>/schema.json`, `<WaterDir>/dictionary.json` surfaces, the
//! drained events (`<WaterDir>/Harness/events.json`, else
//! `<WaterDir>/events.json`) and `<WaterDir>/maps/Mountain.json`, normalizes
//! observed `Port` values 1:1 schema-first (schema symbols, then
//! dictionary-only surfaces), writes `<WaterDir>/reverse.json` and emits
//! Mountain-side stub artifacts for schema surfaces under
//! `<WaterDir>/Reverse/Mountain/Generated/`. Dictionary surfaces aliasing a
//! schema callable method (final `/` segment equal to the method name) are
//! excluded from the declared union and counted and listed separately as
//! `aliases`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Reverse` owns the
//!   refusals (missing schema, events or map, malformed JSON, naming gate).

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

pub use Hosted::{Code, File, JSON};

pub mod Aliases_Of;

pub mod Callable;

pub mod Declared;

pub mod Gate;

pub mod Normalize;

pub mod Normalize_Preferred;

pub mod Reverse;

pub mod Status_Of;

pub mod Symbols;

pub mod Union_Declared;
