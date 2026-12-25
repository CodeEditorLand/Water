//! # Emit::Test::Support::Text::Named_Digest: Extracts a named 64-hex digest literal from generated source
//!
//! ## Contract
//!
//! - Leaf `Support::Text::Named_Digest` of `Emit::Test`; the parent router
//!   contract applies.

/// Extracts a named 64-hex digest literal from generated source.
pub(crate) fn Fn(Text:&str, Name:&str) -> String {
	let Flat = crate::Support::Text::Squash::Fn(Text);

	let Marker = format!("pubconst{}:&str=\"", Name);

	let At = Flat
		.find(&Marker)
		.unwrap_or_else(|| panic!("missing digest {Name}: {Text}"));

	let Rest = &Flat[At + Marker.len()..];

	let Digest:String = Rest.chars().take_while(|Each| *Each != '"').collect();

	assert_eq!(
		Digest.len(),
		64,
		"{Name} digest must be 64 hex chars: {Digest}"
	);

	assert!(
		Digest.chars().all(|Each| Each.is_ascii_hexdigit()),
		"{Name} digest must be hex: {Digest}"
	);

	Digest
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
