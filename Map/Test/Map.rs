//! # Map::Test::Map: dictionary refusal and map generation contract
//!
//! ## Contract
//!
//! - `Setup(Dictionary) -> (TempDir, PathBuf)`: builds a `WaterDir` holding an
//!   optional `Dictionary.json`.
//! - `Map_Path(WaterDir) -> PathBuf`: `<WaterDir>/Map/Mountain.json`.
//! - Proves a missing, malformed or empty-`surfaces` `Dictionary.json` is
//!   refused with `Dictionary_Missing` and writes no map.
//! - Proves a valid dictionary yields sorted unique exact rows with `surface`,
//!   `candidate`, `tile`, `match` and `score` only, no file or manual
//!   provenance, and returns the row count.
//! - Proves observed surfaces from `Coverage.json` augment the candidate
//!   dictionary (`ExtHostRPC/MainThreadChatAgentsShape2` and
//!   `VSCodeAPI/comments/createCommentController`), bare schema symbols are
//!   pruned and ignored, repeated runs are byte-identical, and malformed
//!   coverage is refused.
//!
//! ## Limits
//!
//! - Fixture tests only; they do not scan a Mountain tree or read a real
//!   schema.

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

#[path = "Map/Map.rs"]
pub mod Map;

#[path = "Map/Support.rs"]
mod Support;
