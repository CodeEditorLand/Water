//! # Reverse::Test::Reverse::Events::Harness_Events_Shape_And_Unmatched_Gap_Rows: Harness_Events_Shape_And_Unmatched_Gap_Rows
//!
//! ## Contract
//!
//! - Leaf `Events::Harness_Events_Shape_And_Unmatched_Gap_Rows` of `Reverse::Test::Reverse`; the parent router contract applies.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::{Code, JSON};

use ::Reverse::{
	Identity::{
		Aliases,
		Callable,
		Declared,
		Gate,
		Normalize,
		Preferred,
		Status,
		Symbols,
		Union,
	},
	Reverse,
};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Asserts drained-shape events normalize, unmatched gap rows stay verbatim
/// and sorted, unmatched ports never become artifacts, and per-surface
/// `STATUS` is `observed`, `emitted` or `declared_only`.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Fixture::Write_Schema::Fn(&Dir);

	crate::Support::Fixture::Write_Dictionary::Fn(&Dir);

	crate::Support::Fixture::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events_Harness::Fn(
		&Dir,
		&[
			"VSCodeAPI/languages/registerHoverProvider",
			"completionProvider",
			"VSCodeAPI/languages/registerTotallyUnknownProvider",
			"hoverProviderExtra",
			"notASurface",
		],
	);

	let Value = Reverse::Fn::Fn(&Dir).expect("reverse");

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "observed"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "unmatched"), Some(3));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/observed"),
		vec!["completionProvider", "registerHoverProvider"]
	);

	// Exact matching only: unknown names and non-symbols are gap rows kept
	// verbatim and sorted.
	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/unmatched"),
		vec![
			"VSCodeAPI/languages/registerTotallyUnknownProvider",
			"hoverProviderExtra",
			"notASurface"
		]
	);

	// Unmatched ports never become artifacts.
	for Name in crate::Support::Text::Strings::Fn(&Value, "/unmatched") {
		assert!(
			!Dir.join("Reverse/Mountain/Generated")
				.join(format!("{Name}.rs"))
				.is_file(),
			"unmatched port emitted an artifact: {Name}"
		);
	}

	// Per-surface status: observed wins over emitted, emitted is map-only,
	// declared_only is neither.
	assert_eq!(
		Code::Const::Fn(
			&std::fs::read_to_string(
				Dir.join("Reverse/Mountain/Generated/registerHoverProvider.rs")
			)
			.expect("hover stub"),
			"STATUS"
		)
		.as_deref(),
		Some("observed")
	);

	assert_eq!(
		Code::Const::Fn(
			&std::fs::read_to_string(Dir.join(
				"Reverse/Mountain/Generated/registerDefinitionProvider.rs"
			))
			.expect("definition stub"),
			"STATUS"
		)
		.as_deref(),
		Some("emitted")
	);

	assert_eq!(
		Code::Const::Fn(
			&std::fs::read_to_string(
				Dir.join("Reverse/Mountain/Generated/hoverProvider.rs")
			)
			.expect("field stub"),
			"STATUS"
		)
		.as_deref(),
		Some("declared_only")
	);
}
