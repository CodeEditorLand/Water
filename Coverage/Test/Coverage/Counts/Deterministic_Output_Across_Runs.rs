//! # Coverage::Test::Coverage::Counts::Deterministic_Output_Across_Runs: Deterministic_Output_Across_Runs
//!
//! ## Contract
//!
//! - Leaf `Counts::Deterministic_Output_Across_Runs` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks that repeated runs produce identical values and output bytes.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	crate::Support::Model::Write_Dictionary::Fn(&Dir);

	crate::Support::Model::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Generated::Fn(&Dir);

	crate::Support::Fixture::Write_Events::Fn(&Dir, &["completionProvider"]);

	let First =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("first run");

	let FirstText =
		std::fs::read_to_string(Dir.join("Coverage.json")).expect("first file");

	assert_eq!(
		First,

		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("second run")
	);

	assert_eq!(
		FirstText,

		std::fs::read_to_string(Dir.join("Coverage.json"))
			.expect("second file")
	);

	assert!(!FirstText.is_empty());
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::json;

use tempfile::TempDir;

use Coverage::Coverage;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
