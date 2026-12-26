//! # Emit::Emit::Support::Manifests::Manifest_Text: manifest JSON text
//!
//! ## Contract
//!
//! - `Fn(Files:&BBTreeSet<String>) -> String`: renders the manifest JSON
//!   (sorted file list) deterministically, ending with a newline.
//!
//! ## Limits
//!
//! - Pretty-printed JSON; it does not validate path safety.

/// Renders the manifest JSON (sorted file list) deterministically.
pub(in super::super::super) fn Fn(Files:&BBTreeSet<String>) -> String {

	let Value = serde_json::json!({ "files": Files });

	let mut Out = serde_json::to_string_pretty(&Value)
		.unwrap_or_else(|_| String::from("{}"));

	Out.push('\n');

	Out
}

use bbtree::unsync::BBTreeSet;
