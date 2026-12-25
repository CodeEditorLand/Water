//! # Emit::Test::Support::Text::Squash: Removes all whitespace from `Text` for structural comparisons
//!
//! ## Contract
//!
//! - Leaf `Support::Text::Squash` of `Emit::Test`; the parent router contract
//!   applies.

/// Removes all whitespace from `Text` for structural comparisons.
pub(crate) fn Fn(Text:&str) -> String {
	Text.chars().filter(|Each| !Each.is_whitespace()).collect()
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
