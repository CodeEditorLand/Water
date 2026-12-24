//! # Parity::Test::Parity::Parity::Dictionary_Aliases_Are_Excluded_From_Declared: Dictionary_Aliases_Are_Excluded_From_Declared
//!
//! ## Contract
//!
//! - Leaf `Parity::Dictionary_Aliases_Are_Excluded_From_Declared` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves full-path dictionary aliases of schema methods are excluded from
/// declared and counted as `aliases`, while distinct surfaces and bare
/// duplicates remain declared.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				// Alias of the schema callable method registerHoverProvider.
				"VSCodeAPI/languages/registerHoverProvider",
				// Final segment names an interface field, not a callable
				// method: a distinct dictionary surface, not an alias.
				"VSCodeAPI/languages/hoverProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks",
				// Bare duplicate of a schema method is deduplicated, not an
				// alias (aliases have a `/` path prefix).
				"registerHoverProvider"
			]
		}),
	)
	.expect("write Dictionary.json");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&[crate::Support::Events::Event::Fn("VSCodeAPI/languages/registerHoverProvider", 4, 8, false)],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "declared"), Some(4));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "aliases"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "fields"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "observed"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "unexercised"), Some(3));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "match"), Some(1));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/aliases"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/unexercised"),
		vec![
			"VSCodeAPI/languages/hoverProvider",
			"VSCodeAPI/tasks/fetchTasks",
			"setNotebookTypeResolver"
		]
	);

	assert_eq!(crate::Support::Text::Strings::Fn(&Value, "/match"), vec!["registerHoverProvider"]);
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use ::Parity::Parity;

use Hosted::JSON;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
