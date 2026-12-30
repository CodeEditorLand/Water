//! # Harness::Harness::Stage::Activate::Data::File_URI: File URI
//!
//! ## Contract
//!
//! - Leaf `File_URI` of `Harness::Harness::Stage::Activate::Data`; the parent
//!   router contract applies.

/// One file URI in the shape `URI.revive` accepts.
pub fn Fn(Path:&Path) -> Value {

	let (Authority, Text) = URI_Components::Fn(Path);

	let External = Hosted::URL::Try_From_Path::Fn(Path)
		.unwrap_or_else(|| format!("file://{}{}", Authority, Text));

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

use super::URI_Components;
