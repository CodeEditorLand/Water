//! # Emit::Test::Support::Fixture::Row_Candidates: Extracts the map `candidate` values from row JSON strings
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Row_Candidates` of `Emit::Test`; the parent router
//!   contract applies.

/// Extracts the map `candidate` values from row JSON strings.
pub(crate) fn Fn(Rows:&[String]) -> Vec<String> {
	Rows.iter()
		.filter_map(|Row| serde_json::from_str::<serde_json::Value>(Row).ok())
		.filter_map(|Value| {
			Value
				.get("candidate")
				.and_then(|Item| Item.as_str())
				.map(str::to_string)
		})
		.collect()
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
