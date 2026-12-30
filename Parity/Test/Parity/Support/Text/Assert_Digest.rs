//! # Parity::Test::Parity::Support::Text::Assert_Digest: Assert_Digest

//! ## Contract
//!
//! - Leaf `Support::Text::Assert_Digest` of `Parity::Test::Parity`; the parent
//!   router contract applies.

/// Asserts a lowercase hex SHA-256 digest.
pub fn Fn(Text:&str, Label:&str) {

	assert_eq!(Text.len(), 64, "digest length drifted for {Label}");

	assert!(
		Text.chars().all(|Char| {
			Char.is_ascii_hexdigit() && !Char.is_ascii_uppercase()
		}),

		"digest not lowercase hex for {Label}: {Text}"
	);
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
