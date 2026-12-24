//! # Reverse::Test::Reverse::Artifacts::Clears_Stale_Artifacts: Clears_Stale_Artifacts
//!
//! ## Contract
//!
//! - Leaf `Artifacts::Clears_Stale_Artifacts` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Asserts a pre-existing stub in `Generated` is removed by the run.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Fixture::Write_Schema::Fn(&Dir);

	crate::Support::Fixture::Write_Dictionary::Fn(&Dir);

	crate::Support::Fixture::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events_Root::Fn(&Dir, &["hoverProvider"]);

	let Stale = Dir
		.join("Reverse")
		.join("Mountain")
		.join("Generated")
		.join("RemovedSurface.rs");

	std::fs::create_dir_all(Stale.parent().expect("generated parent"))
		.expect("create generated dir");

	std::fs::write(&Stale, "// stale\n").expect("write stale stub");

	let _ = Reverse::Fn::Fn(&Dir).expect("reverse");

	assert!(!Stale.exists(), "stale stub survived the run");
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
