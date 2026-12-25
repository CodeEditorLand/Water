//! # Emit::Test::Support::Text::Parse: Parses an emitted Rust file and panics with its name when it is invalid
//!
//! ## Contract
//!
//! - Leaf `Support::Text::Parse` of `Emit::Test`; the parent router contract
//!   applies.

/// Parses an emitted Rust file and panics with its name when it is invalid.
pub(crate) fn Fn(Name:&str, Text:&str) {
	syn::parse_file(Text).unwrap_or_else(|Error| {
		panic!("emitted {Name} does not parse: {Error}")
	});
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
