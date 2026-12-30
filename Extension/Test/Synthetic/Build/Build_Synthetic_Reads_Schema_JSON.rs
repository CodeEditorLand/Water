//! # LibraryExtension::Test::Synthetic::Build::Build_Synthetic_Reads_Schema_JSON: Build_Synthetic_Reads_Schema_JSON
//!
//! ## Contract
//!
//! - Leaf `Build::Build_Synthetic_Reads_Schema_JSON` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

#[test]
fn Fn() {

	let Model = crate::Support::Model::Fixture_Model::Fn();

	let Dir = tempfile::tempdir().expect("temp dir");

	let Schema = Dir.path().join("Schema.json");

	Hosted::JSON::Write::Fn(&Schema, &Model).expect("write Schema.json");

	let Dictionary = crate::Support::Fixture::Write_Dictionary::Fn(Dir.path());

	crate::Support::Fixture::Write_Policy::Fn(Dir.path());

	let Out = Dir.path().join("out");

	assert_eq!(
		Build::Synthetic::Fn::Fn(&Schema, &Dictionary, &Out)
			.expect("synthetic build reads Schema.json"),

		4
	);

	assert!(Out.join("extension.js").is_file());

	assert!(Out.join("package.json").is_file());

	assert!(Out.join("Dictionary.json").is_file());

	assert!(Out.join("FuzzSkip.json").is_file());

	assert_eq!(
		Build::Synthetic::Fn::Fn(
			&Dir.path().join("missing.json"),

			&Dictionary,

			&Out
		),

		Err("Schema_Missing".to_string())
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
