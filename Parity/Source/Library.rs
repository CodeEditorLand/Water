//! # Parity::Library: the replay parity crate root
//!
//! ## Contract
//!
//! - Declares the replay parity pass lifted out of the Water Element: it reads
//!   `<WaterDir>/Schema.json`, `<WaterDir>/Dictionary.json` surfaces, the
//!   Reverse stubs under `<WaterDir>/Reverse/Mountain/Generated/` and the
//!   recorded events (`<WaterDir>/Harness/Events.json`, else
//!   `<WaterDir>/Events.json`), classifies every declared surface (schema
//!   callable methods union distinct dictionary surfaces; dictionary surfaces
//!   aliasing a schema callable method are excluded and counted as `aliases`;
//!   interface fields are excluded and counted separately as `fields`) as
//!   `match`, `expected` (expected probe failure), `mismatch` or `unexercised`,
//!   writes `<WaterDir>/Parity.json` with comparison metadata (`reference`,
//!   `candidate`, `independent`, `feasible`, `proven`, `status`), writes the
//!   recorded replay as `<WaterDir>/Replay.json` and emits a deterministic
//!   receipt with input digests, counts and comparison metadata under
//!   `<WaterDir>/receipts/Parity.json`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Parity` owns the refusals
//!   (missing schema, dictionary, events or reverse artifacts, malformed JSON,
//!   invalid stub).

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

pub mod Parity;
