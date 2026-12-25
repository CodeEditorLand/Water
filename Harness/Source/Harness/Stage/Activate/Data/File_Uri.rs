//! # Harness::Harness::Stage::Activate::Data::File_Uri: File Uri
//!
//! ## Contract
//!
//! - Leaf `File_Uri` of `Harness::Harness::Stage::Activate::Data`; the parent
//!   router contract applies.

/// One file URI in the shape `URI.revive` accepts.
pub fn Fn(Path:&Path) -> Value {
	let (Authority, Text) = Uri_Components::Fn(Path);

	let External = reqwest::Url::from_file_path(Path)
		.map(|Url| Url.to_string())
		.unwrap_or_else(|_| format!("file://{}{}", Authority, Text));

	json!({
		"$mid": 1,
		"authority": Authority,
		"external": External,
		"fragment": "",
		"path": Text,
		"query": "",
		"scheme": "file"
	})
}

use std::path::Path;

use serde_json::{Value, json};

use super::Uri_Components;
