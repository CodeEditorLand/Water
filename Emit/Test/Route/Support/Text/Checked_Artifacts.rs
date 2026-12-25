//! # Emit::Test::Support::Text::Checked_Artifacts: The canonical reverse-pass artifact paths pinned by `Emit/Summary.json`; tests derive the reverse fixture from that sing
//!
//! ## Contract
//!
//! - Leaf `Support::Text::Checked_Artifacts` of `Emit::Test`; the parent router
//!   contract applies.

/// The canonical reverse-pass artifact paths pinned by `Emit/Summary.json`;
/// tests derive the reverse fixture from that single checked-in list instead
/// of keeping another literal copy.
pub(crate) fn Fn() -> Vec<String> {
	crate::Support::Text::Checked_Summary::Fn()["reverse"]["artifacts"]
		.as_array()
		.expect("checked reverse artifacts")
		.iter()
		.map(|Item| Item.as_str().expect("artifact path").to_string())
		.collect()
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
