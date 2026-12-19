//! # WaterReverse::Library: the reverse pass crate root
//!
//! ## What this is
//!
//! The reverse pass lifted out of the Water Element so it builds on its own:
//! reads `<WaterDir>/schema.json`, `<WaterDir>/dictionary.json` surfaces, the
//! drained events (`<WaterDir>/Harness/events.json`, else
//! `<WaterDir>/events.json`) and `<WaterDir>/maps/Mountain.json`, normalizes
//! observed `Port` values 1:1 against the union of exact schema declared names
//! and dictionary surfaces, writes `<WaterDir>/reverse.json` and emits
//! Mountain-side stub artifacts for schema surfaces under
//! `<WaterDir>/Reverse/Mountain/Generated/`.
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

pub mod Reverse;
