//! # Map::Library: the schema surface name map crate root
//!
//! ## Contract
//!
//! - Declares the `Map` generator lifted out of the Water Element: it derives
//!   one exact row per surface in `dictionary.json` and writes
//!   `<water-dir>/Map/Mountain.json`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Map` owns the refusal
//!   (`Dictionary_Missing`).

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

pub use Hosted::{File, JSON, Walk};
pub use Lexical::Token;

pub mod Map;
