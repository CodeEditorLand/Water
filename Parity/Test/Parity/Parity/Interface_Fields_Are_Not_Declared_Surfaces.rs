//! # Parity::Test::Parity::Parity::Interface_Fields_Are_Not_Declared_Surfaces: Interface_Fields_Are_Not_Declared_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Parity::Interface_Fields_Are_Not_Declared_Surfaces` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves interface field ports are excluded from declared and observed and
/// counted as `fields`.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&vec![
			crate::Support::Events::Event::Fn("completionProvider", 4, 8, false),
			crate::Support::Events::Event::Fn("hoverProvider", 2, 4, false),
		],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	// Only the two field-named ports are recorded; both are excluded from
	// declared and observed, so nothing is classified. The dictionary alias is
	// also excluded from declared and counted as `aliases`.
	assert_eq!(crate::Support::Text::Count::Fn(&Value, "declared"), Some(4));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "aliases"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "fields"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "observed"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "unexercised"), Some(4));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "match"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "expected"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "mismatch"), Some(0));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/aliases"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert!(crate::Support::Text::Strings::Fn(&Value, "/match").is_empty());

	assert!(crate::Support::Text::Strings::Fn(&Value, "/expected").is_empty());

	assert!(crate::Support::Text::Strings::Fn(&Value, "/mismatch").is_empty());

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/unexercised"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"registerHoverProvider",
			"setNotebookTypeResolver"
		]
	);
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
