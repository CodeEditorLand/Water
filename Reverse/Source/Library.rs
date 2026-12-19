//! # Reverse::Library: the reverse pass crate root
//!
//! ## Contract
//!
//! - Declares the `Identity` and `Reverse` modules and re-exports
//!   `Hosted::{Code, File, JSON}`.
//! - `MUST` build as a standalone crate: the reverse pass reads
//!   `<WaterDir>/schema.json`, `<WaterDir>/dictionary.json` surfaces, the
//!   drained events (`<WaterDir>/Harness/events.json`, else
//!   `<WaterDir>/events.json`) and `<WaterDir>/Map/Mountain.json`, writes
//!   `<WaterDir>/reverse.json` and emits Mountain-side stubs for schema
//!   surfaces under `<WaterDir>/Reverse/Mountain/Generated/`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Reverse` owns the refusals
//!   (missing schema, events or map, malformed JSON, naming gate).
//! - `Crate root:` this file declares the module tree and retains the existing
//!   `pub use Hosted::{Code, File, JSON}` re-export.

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

/// Surface identity delegates over `Core::Surface`.
pub mod Identity;

/// The reverse pass entry, artifact writer and generators.
pub mod Reverse;
