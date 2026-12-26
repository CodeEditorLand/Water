//! # LibraryExtension::Test::Synthetic::Build::Build_Derives_FuzzSkip_From_Policy_Data: Build_Derives_FuzzSkip_From_Policy_Data
//!
//! ## Contract
//!
//! - Leaf `Build::Build_Derives_FuzzSkip_From_Policy_Data` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Water = Dir.path().join("water");

	std::fs::create_dir_all(&Water).expect("water dir");

	crate::Support::Fixture::Write_Dictionary::Fn(&Water);

	// No policy in WaterDir: explicit fixture path supplies the policy.
	let Out = Dir.path().join("out");

	Build::With_Policy::Fn(
		&Water,

		&crate::Support::Path::Fixture_Policy::Fn(),

		&Out,
	)
	.expect("build with fixture policy path");

	let Fixture = crate::Support::Fixture::Policy_JSON::Fn(&Out);

	assert_eq!(
		crate::Support::Fixture::FuzzSkip_Surfaces::Fn(&Fixture),

		vec!["VSCodeAPI/env/openExternal"]
	);

	assert_eq!(
		crate::Support::Fixture::Fuzzable_Surfaces::Fn(&Fixture),

		vec![
			"VSCodeAPI/commands/executeCommand",

			"VSCodeAPI/window/activeTextEditor"
		]
	);

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(&Fixture, "Mock"),

		vec![
			"VSCodeAPI/window/showInputBox",

			"VSCodeAPI/window/showOpenDialog",

			"VSCodeAPI/window/showQuickPick",

			"VSCodeAPI/window/showSaveDialog",

			"VSCodeAPI/window/showWorkspaceFolderPick"
		]
	);

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(
			&Fixture, "Sandbox"
		),

		vec!["VSCodeAPI/workspace/applyEdit"]
	);

	for Key in ["FuzzSkip", "Mock", "Sandbox"] {
		for Entry in
			Fixture[Key].as_array().unwrap_or_else(|| panic!("{Key} array"))

		{
			crate::Support::Assert::Assert_Entry_Fields::Fn(Entry);
		}
	}

	for Entry in Fixture["FuzzSkip"].as_array().expect("FuzzSkip array") {
		assert!(
			!Entry["Reason"].as_str().expect("Reason string").is_empty(),

			"skip entry keeps its reason"
		);
	}

	assert_eq!(Fixture["Mock"][0]["Effect"], serde_json::json!("Interactive"));

	assert_eq!(Fixture["Mock"][0]["Strategy"], serde_json::json!("Mock"));

	assert_eq!(Fixture["Sandbox"][0]["Effect"], serde_json::json!("Mutating"));

	assert_eq!(Fixture["Sandbox"][0]["Strategy"], serde_json::json!("Sandbox"));

	// A different policy yields different generated strategy maps: the output
	// is derived from Policy.json, not a Rust-side constant.
	let Custom = Dir.path().join("custom-Policy.json");

	std::fs::write(
		&Custom,

		serde_json::json!({
			"surfaces": [
				{
					"Channel": "custom",
					"Effect": "External",
					"Reason": "custom skip reason",
					"Skip": true,
					"Strategy": "Skip",
					"Surface": "VSCodeAPI/custom/skip"
				},
				{
					"Channel": "custom",
					"Effect": "Read",
					"Reason": "",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/custom/run"
				},
				{
					"Channel": "custom",
					"Effect": "Interactive",
					"Reason": "custom mock reason",
					"Skip": false,
					"Strategy": "Mock",
					"Surface": "VSCodeAPI/custom/mock"
				},
				{
					"Channel": "custom",
					"Effect": "Mutating",
					"Reason": "custom sandbox reason",
					"Skip": false,
					"Strategy": "Sandbox",
					"Surface": "VSCodeAPI/custom/sandbox"
				},
				{
					"Channel": "custom",
					"Effect": "External",
					"Reason": "external wins over fuzz",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/custom/external"
				}
			]
		})
		.to_string(),
	)
	.expect("write custom policy");

	let Custom_Out = Dir.path().join("custom-out");

	Build::With_Policy::Fn(&Water, &Custom, &Custom_Out)
		.expect("build with custom policy");

	let Custom_Value = crate::Support::Fixture::Policy_JSON::Fn(&Custom_Out);

	assert_eq!(
		crate::Support::Fixture::FuzzSkip_Surfaces::Fn(&Custom_Value),

		vec!["VSCodeAPI/custom/skip", "VSCodeAPI/custom/external"]
	);

	assert_eq!(
		Custom_Value["FuzzSkip"][0]["Reason"],

		serde_json::json!("custom skip reason")
	);

	// External effect is skipped even when the strategy is Fuzz.
	assert_eq!(
		crate::Support::Fixture::Fuzzable_Surfaces::Fn(&Custom_Value),

		vec!["VSCodeAPI/custom/run"]
	);

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(
			&Custom_Value,

			"Mock"
		),

		vec!["VSCodeAPI/custom/mock"]
	);

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(
			&Custom_Value,

			"Sandbox"
		),

		vec!["VSCodeAPI/custom/sandbox"]
	);

	assert_eq!(Custom_Value["Mock"][0]["Strategy"], serde_json::json!("Mock"));

	assert_eq!(
		Custom_Value["Sandbox"][0]["Strategy"],

		serde_json::json!("Sandbox")
	);

	// The fixture's surfaces do not leak into a custom-policy build.
	assert!(
		!Custom_Value.to_string().contains("VSCodeAPI/window/showInputBox")
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
