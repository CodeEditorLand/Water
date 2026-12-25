//! # Emit::Test::Support::Fixture::Map_Row: Builds one map row JSON string for `Candidate`
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Map_Row` of `Emit::Test`; the parent router
//!   contract applies.

/// Builds one map row JSON string for `Candidate`.
pub(crate) fn Fn(Candidate:&str) -> String {
	format!(
		r#"{{
	"candidate": "{Candidate}",
	"match": "exact",
	"score": 1,
	"surface": "{Candidate}",
	"tile": "Mountain/{Candidate}"
}}"#
	)
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
