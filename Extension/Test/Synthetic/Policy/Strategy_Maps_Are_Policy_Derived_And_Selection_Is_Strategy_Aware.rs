//! # LibraryExtension::Test::Synthetic::Policy::Strategy_Maps_Are_Policy_Derived_And_Selection_Is_Strategy_Aware: Strategy_Maps_Are_Policy_Derived_And_Selection_Is_Strategy_Aware
//!
//! ## Contract
//!
//! - Leaf `Policy::Strategy_Maps_Are_Policy_Derived_And_Selection_Is_Strategy_Aware` of `LibraryExtension::Test::Synthetic`; the parent router contract applies.

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Water = Dir.path().join("water");

	std::fs::create_dir_all(&Water).expect("water dir");

	crate::Support::Fixture::Write_Dictionary::Fn(&Water);

	let Out = Dir.path().join("out");

	Build::With_Policy::Fn(
		&Water,

		&crate::Support::Path::Fixture_Policy::Fn(),

		&Out,
	)
	.expect("build with fixture policy");

	let Generated = crate::Support::Fixture::Policy_JSON::Fn(&Out);

	let Policy_Text =
		std::fs::read_to_string(crate::Support::Path::Fixture_Policy::Fn())
			.expect("read fixture policy");

	let Policy:serde_json::Value =
		serde_json::from_str(&Policy_Text).expect("fixture policy JSON");

	let Surfaces = Policy["surfaces"].as_array().expect("surfaces array");

	let mut Expected_Skip:Vec<serde_json::Value> = Vec::new();

	let mut Expected_Fuzz:Vec<String> = Vec::new();

	let mut Expected_Mock:Vec<serde_json::Value> = Vec::new();

	let mut Expected_Sandbox:Vec<serde_json::Value> = Vec::new();

	for Row in Surfaces {
		let Surface = Row["Surface"].as_str().expect("Surface").to_string();

		let Strategy = Row["Strategy"].as_str().expect("Strategy");

		let Effect = Row["Effect"].as_str().expect("Effect");

		if Row["Skip"].as_bool().unwrap_or(false)

			|| Strategy == "Skip"
			|| Effect == "External"
		{
			Expected_Skip.push(Row.clone());
		} else if Strategy == "Fuzz" {
			Expected_Fuzz.push(Surface);
		} else if Strategy == "Mock" {
			Expected_Mock.push(Row.clone());
		} else if Strategy == "Sandbox" {
			Expected_Sandbox.push(Row.clone());
		}
	}

	assert_eq!(
		crate::Support::Fixture::FuzzSkip_Surfaces::Fn(&Generated),

		Expected_Skip
			.iter()
			.map(|Row| Row["Surface"].as_str().unwrap().to_string())
			.collect::<Vec<String>>()
	);

	assert_eq!(
		crate::Support::Fixture::Fuzzable_Surfaces::Fn(&Generated),

		Expected_Fuzz
	);

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(
			&Generated, "Mock"
		),

		Expected_Mock
			.iter()
			.map(|Row| Row["Surface"].as_str().unwrap().to_string())
			.collect::<Vec<String>>()
	);

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(
			&Generated, "Sandbox"
		),

		Expected_Sandbox
			.iter()
			.map(|Row| Row["Surface"].as_str().unwrap().to_string())
			.collect::<Vec<String>>()
	);

	for (Key, Expected) in [
		("FuzzSkip", &Expected_Skip),

		("Mock", &Expected_Mock),

		("Sandbox", &Expected_Sandbox),
	] {
		let Actual =
			Generated[Key].as_array().unwrap_or_else(|| panic!("{Key} array"));

		assert_eq!(Actual.len(), Expected.len(), "{Key} entry count");

		for (Entry, Row) in Actual.iter().zip(Expected.iter()) {
			crate::Support::Assert::Assert_Entry_Fields::Fn(Entry);

			for Field in ["Surface", "Effect", "Strategy", "Reason", "Channel"]
			{
				assert_eq!(
					Entry[Field], Row[Field],

					"{Key} {Field} is derived from Policy.json"
				);
			}
		}
	}

	let Text = Compiled::Text;

	// Strategy maps and per-surface dispatch are loaded from FuzzSkip.json.
	for Needle in [
		"function LoadFuzzSkipData(",

		"Array.isArray(Raw.Fuzzable)",

		"Array.isArray(Raw.Mock)",

		"Array.isArray(Raw.Sandbox)",

		"const StrategyBySurface",

		"function RegisterStrategy(",

		"RegisterStrategy(FuzzableEntries, \"Fuzz\")",

		"RegisterStrategy(MockEntries, \"Mock\")",

		"RegisterStrategy(SandboxEntries, \"Sandbox\")",

		"RegisterStrategy(FuzzSkipEntries, \"Skip\")",

		"function StrategyFor(",

		"StrategyFor(Surface) !== \"Skip\"",

		"function RunSurface(",

		"Strategy === \"Skip\"",

		"Strategy === \"Mock\"",

		"Strategy === \"Sandbox\"",

		"MockSurface(Surface, Native)",

		"SandboxSurface(Surface, Native)",

		"FuzzSurface(Surface, Native)",

		"function MockSurface(",

		"function SandboxSurface(",

		"await Value.then(",

		"SandboxIndex += 1;",

		"function MinimalArgs(",

		"workbench.action.closeQuickOpen",

		"function IsUntitled(",

		"untitled:water-sandbox-",

		"Value.scheme === \"untitled\"",

		"\"mock/\" + (Result.Ok ? \"ok\" : \"fail\")",

		"\"sandbox/\" + (Result.Ok ? \"ok\" : \"fail\")",

		"\"fuzz/\" + (Result.Ok ? \"ok\" : \"fail\")",
	] {
		assert!(
			Text.contains(Needle),

			"compiled extension missing strategy logic: {Needle}"
		);
	}

	// No non-Fuzz fixture surface is hardcoded in the compiled extension:
	// every strategy comes from generated FuzzSkip.json data.
	for Row in Surfaces {
		if Row["Strategy"].as_str() == Some("Fuzz") {
			continue;
		}

		let Surface = Row["Surface"].as_str().expect("Surface");

		assert!(
			!Text.contains(&format!("\"{Surface}\"")),

			"hardcoded non-Fuzz surface {Surface} remains in compiled \
			 extension"
		);
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
