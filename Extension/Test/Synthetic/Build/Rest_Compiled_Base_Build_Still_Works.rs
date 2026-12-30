//! # LibraryExtension::Test::Synthetic::Build::Rest_Compiled_Base_Build_Still_Works: Rest_Compiled_Base_Build_Still_Works
//!
//! ## Contract
//!
//! - Leaf `Build::Rest_Compiled_Base_Build_Still_Works` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Water = Dir.path();

	crate::Support::Fixture::Write_Dictionary::Fn(Water);

	crate::Support::Fixture::Write_Policy::Fn(Water);

	let Out = Dir.path().join("out");

	Build::Fn::Fn(Water, &Out).expect("Rest-compiled base build writes");

	let FuzzSkip = crate::Support::Fixture::Policy_JSON::Fn(&Out);

	assert_eq!(
		crate::Support::Fixture::FuzzSkip_Surfaces::Fn(&FuzzSkip).len(),

		1
	);

	assert_eq!(
		FuzzSkip["FuzzSkip"][0]["Reason"],

		serde_json::json!("opens an external application")
	);

	assert_eq!(FuzzSkip["FuzzSkip"][0]["Strategy"], serde_json::json!("Skip"));

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(&FuzzSkip, "Mock")
			.len(),

		5
	);

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(
			&FuzzSkip, "Sandbox"
		)
		.len(),

		1
	);

	assert_eq!(
		crate::Support::Fixture::Fuzzable_Surfaces::Fn(&FuzzSkip).len(),

		2
	);

	assert_eq!(
		std::fs::read_to_string(Out.join("extension.js"))
			.expect("read extension.js"),

		Eliminate::Stage::Emit::Form::Fn(
			&Out.join("extension.js"),

			Compiled::Text,

			LibraryExtension::Producer,
		)
		.expect("render extension.js")
	);

	assert!(!Compiled::Text.is_empty());

	assert!(Compiled::Text.contains("waterProbe.fuzz"));

	assert!(Compiled::Text.contains("waterProbe.ui"));

	// Fuzzer and UI record the exact VS Code surface as Port; ok/fail lives in
	// the flow field and error flag, with step/error detail in the stack.
	assert!(!Compiled::Text.contains("Extension/Fuzz/"));

	assert!(!Compiled::Text.contains("Extension/UI/"));

	assert!(
		Compiled::Text.contains("\"fuzz/\" + (Result.Ok ? \"ok\" : \"fail\")")
	);

	assert!(Compiled::Text.contains("\"ui/\" + (Ok ? \"ok\" : \"fail\")"));

	for Surface in [
		"VSCodeAPI/commands/executeCommand",

		"VSCodeAPI/workspace/openTextDocument",

		"VSCodeAPI/window/showTextDocument",

		"VSCodeAPI/window/activeTextEditor",
	] {
		assert!(
			Compiled::Text.contains(&format!("\"{Surface}\"")),

			"compiled extension missing exact surface {Surface}"
		);
	}

	let Package:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Out.join("package.json")).unwrap(),
	)
	.expect("package.json is valid JSON");

	let Commands = crate::Support::Fixture::Package_Commands::Fn(&Package);

	assert!(Commands.contains("waterProbe.fuzz"));

	assert!(Commands.contains("waterProbe.find"));

	assert!(Commands.contains("waterProbe.ui"));

	assert!(
		Commands.iter().all(|Each| !Each.starts_with("waterProbe.call.")),

		"base build has no schema-derived commands"
	);

	assert_eq!(
		std::fs::read_to_string(Out.join("Dictionary.json")).unwrap(),

		"{\"surfaces\":[]}\n"
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
