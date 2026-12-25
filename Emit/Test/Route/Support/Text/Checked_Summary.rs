//! # Emit::Test::Support::Text::Checked_Summary: The checked-in `Emit/Summary.json` manifest
//!
//! ## Contract
//!
//! - Leaf `Support::Text::Checked_Summary` of `Emit::Test`; the parent router
//!   contract applies.

/// The checked-in `Emit/Summary.json` manifest.
pub(crate) fn Fn() -> Value {
	serde_json::from_str(include_str!("../../../../Summary.json"))
		.expect("Emit/Summary.json parses")
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
