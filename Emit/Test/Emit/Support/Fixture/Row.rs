//! # Emit::Test::Support::Fixture::Row: Builds one map row JSON string for `Candidate` with match `Match`
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Row` of `Emit::Test`; the parent router contract
//!   applies.

/// Builds one map row JSON string for `Candidate` with match `Match`.
pub(crate) fn Fn(Candidate:&str, Match:&str) -> String {
	format!(
		r#"{{
		"candidate": "{Candidate}",
		"match": "{Match}",
		"score": 1,
		"surface": "{Candidate}",
		"tile": "Mountain/{Candidate}"
	}}"#
	)
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
