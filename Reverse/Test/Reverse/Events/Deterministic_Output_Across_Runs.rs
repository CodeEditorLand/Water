//! # Reverse::Test::Reverse::Events::Deterministic_Output_Across_Runs: Deterministic_Output_Across_Runs
//!
//! ## Contract
//!
//! - Leaf `Events::Deterministic_Output_Across_Runs` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Asserts repeated runs produce identical JSON, bytes and artifact snapshots.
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
		],
	);

	let First = Reverse::Fn::Fn(&Dir).expect("first run");

	let FirstText =
		std::fs::read_to_string(Dir.join("Reverse.json")).expect("first file");

	let FirstSnapshot = crate::Support::Text::Snapshot::Fn(&Dir);

	assert_eq!(First, Reverse::Fn::Fn(&Dir).expect("second run"));

	assert_eq!(
		FirstText,
		std::fs::read_to_string(Dir.join("Reverse.json")).expect("second file")
	);

	assert_eq!(FirstSnapshot, crate::Support::Text::Snapshot::Fn(&Dir));

	assert!(!FirstText.is_empty());

	assert!(!FirstSnapshot.is_empty());
}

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
