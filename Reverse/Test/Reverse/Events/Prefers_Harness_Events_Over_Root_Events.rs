//! # Reverse::Test::Reverse::Events::Prefers_Harness_Events_Over_Root_Events: Prefers_Harness_Events_Over_Root_Events
//!
//! ## Contract
//!
//! - Leaf `Events::Prefers_Harness_Events_Over_Root_Events` of `Reverse::Test::Reverse`; the parent router contract applies.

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

/// Asserts `Harness/Events.json` wins over the root `Events.json`.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Fixture::Write_Schema::Fn(&Dir);

	crate::Support::Fixture::Write_Dictionary::Fn(&Dir);

	crate::Support::Fixture::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events_Harness::Fn(&Dir, &["VSCodeAPI/languages/registerHoverProvider"]);

	crate::Support::Fixture::Write_Events_Root::Fn(&Dir, &["completionProvider"]);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Reverse::Fn::Fn(&Dir).expect("reverse"), "/observed"),
		vec!["registerHoverProvider"]
	);
}
