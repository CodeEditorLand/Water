//! # LibraryExtension::Test::Synthetic::UI::UI_Scenarios_Copy_From_Generated_Table: UI_Scenarios_Copy_From_Generated_Table
//!
//! ## Contract
//!
//! - Leaf `UI::UI_Scenarios_Copy_From_Generated_Table` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Proves `Build::Package::Copy_UI::Fn` and both base and synthetic builds copy
/// `WaterDir/UI.json` to `Out/UIScenarios.json`, and copy nothing when the
/// generated table is absent.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = crate::Support::Fixture::Write_Dictionary::Fn(Dir.path());

	crate::Support::Fixture::Write_Policy::Fn(Dir.path());

	let UI = Dir.path().join("UI.json");

	Hosted::JSON::Write::Fn(
		&UI,

		&serde_json::json!({
			"counts": {
				"commands": 1,
				"menus": 0,
				"scenarios": 1,
				"views": 0
			},
			"scenarios": [
				{
					"Command": "water.hello",
					"Id": "command:water.hello",
					"Kind": "command",
					"Title": "Water Hello"
				}
			],
			"source": "extensions"
		}),
	)
	.expect("write UI.json");

	let Expected = std::fs::read(&UI).expect("read UI.json");

	// Direct copy helper.
	let Copy_Out = Dir.path().join("copy");

	std::fs::create_dir_all(&Copy_Out).expect("create copy out");

	Build::Package::Copy_UI::Fn(Dir.path(), &Copy_Out)
		.expect("copy UI scenarios");

	assert_eq!(
		std::fs::read(Copy_Out.join("UIScenarios.json"))
			.expect("read copied scenarios"),

		Expected
	);

	// Base build copies the generated scenario table.
	let Base_Out = Dir.path().join("base");

	Build::Fn::Fn(Dir.path(), &Base_Out).expect("base build");

	assert_eq!(
		std::fs::read(Base_Out.join("UIScenarios.json"))
			.expect("read base scenarios"),

		Expected
	);

	// Synthetic build copies the generated scenario table too.
	let Synthetic_Out = Dir.path().join("synthetic");

	Build::Synthetic::Fn::Fn(
		&crate::Support::Path::Fixture_Schema::Fn(),

		&Dictionary,

		&Synthetic_Out,
	)
	.expect("synthetic build");

	assert_eq!(
		std::fs::read(Synthetic_Out.join("UIScenarios.json"))
			.expect("read synthetic scenarios"),

		Expected
	);

	// Absent source copies nothing on the helper and base build paths.
	std::fs::remove_file(&UI).expect("remove UI.json");

	let Missing_Out = Dir.path().join("missing");

	std::fs::create_dir_all(&Missing_Out).expect("create missing out");

	Build::Package::Copy_UI::Fn(Dir.path(), &Missing_Out)
		.expect("copy absent UI");

	assert!(
		!Missing_Out.join("UIScenarios.json").exists(),

		"absent UI.json copies nothing"
	);

	let Missing_Base = Dir.path().join("missing-base");

	Build::Fn::Fn(Dir.path(), &Missing_Base)
		.expect("base build without UI.json");

	assert!(
		!Missing_Base.join("UIScenarios.json").exists(),

		"base build without UI.json copies nothing"
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
