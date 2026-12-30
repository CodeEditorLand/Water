//! # Core::Test::Surface::Schema::Dictionary_Extracts_Deduplicates_And_Validates: Dictionary_Extracts_Deduplicates_And_Validates
//!
//! ## Contract
//!
//! - Leaf `Schema::Dictionary_Extracts_Deduplicates_And_Validates` of
//!   `Core::Test::Surface`; the parent router contract applies.

/// Checks dictionary deduplication, empty-name skipping and refusal texts.
#[test]
fn Fn() {

	assert_eq!(
		Surface::Dictionary::Dictionary::Fn(&json!({
			"surfaces": [
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks",
				"",
				"VSCodeAPI/languages/registerHoverProvider"
			]
		}))
		.iter()
		.cloned()
		.collect::<Vec<_>>(),

		vec![
			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/tasks/fetchTasks"
		]
	);

	let Missing = Surface::Dictionary::Dictionary_Checked::Fn(&json!({}))
		.expect_err("missing surfaces array must refuse");

	assert!(Missing.contains("missing `surfaces` array"), "{Missing}");

	let Non_String = Surface::Dictionary::Dictionary_Checked::Fn(
		&json!({ "surfaces": [1] }),
	)
	.expect_err("non-string entry must refuse");

	assert!(Non_String.contains("not a string"), "{Non_String}");
}

use bbtree::unsync::BBTreeSet;

use serde_json::json;

use Core::{
	Input,
	Join,
	Surface::{self, Identity::Kind},
};

use Schema::Schema::{
	API,
	Shape::{
		Field::Struct as Field,
		Interface::Struct as Interface,
		Method::Struct as Method,
		Model::Struct as Model,
	},
};
