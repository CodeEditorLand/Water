//! # WaterParity::Library: the replay parity crate root
//!
//! ## What this is
//!
//! The replay parity pass lifted out of the Water Element so it builds on its
//! own: reads `<WaterDir>/schema.json`, `<WaterDir>/dictionary.json` surfaces,
//! the WaterReverse stubs under `<WaterDir>/Reverse/Mountain/Generated/` and
//! the recorded events (`<WaterDir>/Harness/events.json`, else
//! `<WaterDir>/events.json`), classifies every declared surface (schema
//! callable methods union distinct dictionary surfaces; dictionary surfaces
//! aliasing a schema callable method are excluded and counted as `aliases`;
//! interface fields are excluded and counted separately as `fields`) as
//! `match`, `expected` (expected probe failure), `mismatch` or `unexercised`,
//! writes `<WaterDir>/parity.json` and
//! emits a deterministic receipt with input digests and counts under
//! `<WaterDir>/receipts/Parity.json`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Parity` owns the
//!   refusals (missing schema, dictionary, events or reverse artifacts,
//!   malformed JSON, invalid stub).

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

pub use Hosted::{Code, File, JSON, Walk};

pub mod Parity;
