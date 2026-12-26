//! # LibraryExtension::Test::Synthetic::Build::Build_Refuses_Missing_Policy: Build_Refuses_Missing_Policy
//!
//! ## Contract
//!
//! - Leaf `Build::Build_Refuses_Missing_Policy` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Water = Dir.path().join("water");

	std::fs::create_dir_all(&Water).expect("water dir");

	crate::Support::Fixture::Write_Dictionary::Fn(&Water);

	let Out = Dir.path().join("out");

	// `<WaterDir>/Policy.json` missing: refuse, write nothing.
	assert_eq!(Build::Fn::Fn(&Water, &Out), Err("Policy_Missing".to_string()));

	assert!(!Out.join("extension.js").exists());

	assert!(!Out.join("FuzzSkip.json").exists());

	// Explicit `--policy` path missing: same refusal.
	let Missing = Dir.path().join("missing-Policy.json");

	assert_eq!(
		Build::With_Policy::Fn(&Water, &Missing, &Out),

		Err("Policy_Missing".to_string())
	);

	// Synthetic path with WaterDir also refuses a missing policy.
	let Model = crate::Support::Model::Fixture_Model::Fn();

	let Schema = Dir.path().join("Schema.json");

	Hosted::JSON::Write::Fn(&Schema, &Model).expect("write Schema.json");

	assert_eq!(
		Build::Synthetic::With_WaterDir::Fn(&Schema, &Water, None, &Out),

		Err("Policy_Missing".to_string())
	);

	// Legacy Synthetic path derives `<WaterDir>` from `Dictionary.json`'s
	// parent.
	assert_eq!(
		Build::Synthetic::Fn::Fn(&Schema, &Water.join("Dictionary.json"), &Out),

		Err("Policy_Missing".to_string())
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
