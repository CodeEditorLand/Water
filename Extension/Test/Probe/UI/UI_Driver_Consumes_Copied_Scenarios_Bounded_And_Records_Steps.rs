//! # LibraryExtension::Test::Probe::UI::UI_Driver_Consumes_Copied_Scenarios_Bounded_And_Records_Steps: UI_Driver_Consumes_Copied_Scenarios_Bounded_And_Records_Steps
//!
//! ## Contract
//!
//! - Leaf `UI::UI_Driver_Consumes_Copied_Scenarios_Bounded_And_Records_Steps`
//!   of `LibraryExtension::Test::Probe`; the parent router contract applies.

/// Proves the built extension consumes the copied `UIScenarios.json`: dedupes
/// and sorts by `ID`, skips unsafe commands and unknown kinds, drives at most
/// 32 safe scenarios with `Step = Scenario.ID` (menu `Command` and view
/// `Container` fallback), and records one `ui/ok` row per driven scenario.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let mut Scenarios:Vec<Value> = Vec::new();

	for Index in (0..30).rev() {
		let Suffix = format!("{Index:02}");

		Scenarios.push(serde_json::json!({
			"Command": format!("safe.{Suffix}"),
			"Id": format!("command:safe.{Suffix}"),
			"Kind": "command",
			"Title": format!("Safe {Suffix}"),
		}));
	}

	// Duplicate ID later in the file; the first occurrence must win.
	Scenarios.push(serde_json::json!({
		"Command": "safe.00",
		"Id": "command:safe.00",
		"Kind": "command",
		"Title": "Duplicate",
	}));

	// Unsafe commands and unknown kinds are loaded but never driven.
	Scenarios.push(serde_json::json!({
		"Command": "workbench.action.quit",
		"Id": "command:workbench.action.quit",
		"Kind": "command",
		"Title": "Quit",
	}));

	Scenarios.push(serde_json::json!({
		"Command": "workbench.action.closeActiveEditor",
		"Id": "command:workbench.action.closeActiveEditor",
		"Kind": "command",
		"Title": "Close",
	}));

	Scenarios.push(serde_json::json!({
		"Command": "water.widget",
		"Id": "widget:water",
		"Kind": "widget",
		"Title": "Widget",
	}));

	// Menu drives its `Command`; views drive `Command` or the `Container`
	// fallback; `view:zz:panel` is the 33rd drivable scenario cut by the bound.
	Scenarios.push(serde_json::json!({
		"Command": "safe.menu",
		"Id": "menu:view/title:safe.menu",
		"Kind": "menu",
		"Menu": "view/title",
		"Title": "view == water",
	}));

	Scenarios.push(serde_json::json!({
		"Container": "water",
		"Id": "view:water:panel",
		"Kind": "view",
		"Title": "Water Panel",
		"View": "water.panel",
	}));

	Scenarios.push(serde_json::json!({
		"Command": "safe.zz",
		"Container": "zz",
		"Id": "view:zz:panel",
		"Kind": "view",
		"Title": "Zz Panel",
		"View": "zz.panel",
	}));

	let Table = serde_json::json!({
		"counts": {
			"commands": 33,
			"menus": 1,
			"scenarios": Scenarios.len(),
			"views": 2
		},
		"scenarios": Scenarios,
		"source": "extensions",
	});

	let Out = crate::Support::Helper::Build_UI_Extension::Fn(
		Dir.path(),

		Some(&Table),
	);

	assert!(
		Out.join("UIScenarios.json").is_file(),

		"build copies UI.json to UIScenarios.json"
	);

	let Result = crate::Support::Helper::Run_UI_Runner::Fn(Dir.path(), &Out);

	let Loaded =
		Result.get("loaded").and_then(Value::as_array).expect("loaded array");

	let IDs:Vec<String> = Loaded
		.iter()
		.map(|Item| {
			Item.get("Id")
				.and_then(Value::as_str)
				.expect("loaded id")
				.to_string()
		})
		.collect();

	assert_eq!(IDs.len(), 36, "unique scenarios loaded: {IDs:?}");

	let mut Sorted = IDs.clone();

	Sorted.sort();

	Sorted.dedup();

	assert_eq!(IDs, Sorted, "loaded scenarios are deduped and sorted by Id");

	assert_eq!(
		Loaded
			.iter()
			.find(|Item| {
				Item.get("Id").and_then(Value::as_str)

					== Some("command:safe.00")
			})
			.expect("safe.00 loaded")
			.get("Title")
			.and_then(Value::as_str),

		Some("Safe 00"),

		"first occurrence wins a duplicate Id"
	);

	let Steps:Vec<String> = Result
		.get("steps")
		.and_then(Value::as_array)
		.expect("steps array")
		.iter()
		.map(|Item| Item.as_str().expect("step").to_string())
		.collect();

	let mut Expected:Vec<String> =
		(0..30).map(|Index| format!("command:safe.{Index:02}:ok")).collect();

	Expected.push("menu:view/title:safe.menu:ok".to_string());

	Expected.push("view:water:panel:ok".to_string());

	assert_eq!(Steps, Expected, "bounded to 32 safe scenarios by Id");

	let Commands:Vec<String> = Result
		.get("commands")
		.and_then(Value::as_array)
		.expect("commands array")
		.iter()
		.map(|Item| Item.as_str().expect("command").to_string())
		.collect();

	let mut Expected_Commands:Vec<String> =
		(0..30).map(|Index| format!("safe.{Index:02}")).collect();

	Expected_Commands.push("safe.menu".to_string());

	Expected_Commands.push("workbench.view.extension.water".to_string());

	assert_eq!(
		Commands, Expected_Commands,

		"kind-based command resolution drives menu and view fallback"
	);

	let Events =
		Result.get("events").and_then(Value::as_array).expect("events array");

	assert_eq!(Events.len(), 32, "one row per driven scenario");

	for (Index, Event) in Events.iter().enumerate() {
		let Step = format!("command:safe.{Index:02}");

		if Index >= 30 {
			continue;
		}

		assert_eq!(
			Event.get("Port").and_then(Value::as_str),

			Some("VSCodeAPI/commands/executeCommand")
		);

		assert_eq!(Event.get("Flow").and_then(Value::as_str), Some("ui/ok"));

		assert_eq!(Event.get("Error").and_then(Value::as_bool), Some(false));

		assert_eq!(
			Event.get("ArgsText").and_then(Value::as_str),

			Some(Step.as_str())
		);

		assert_eq!(
			Event
				.get("Stack")
				.and_then(Value::as_array)
				.expect("stack array")
				.first()
				.and_then(Value::as_str),

			Some(Step.as_str()),

			"recorded stack carries the scenario Id"
		);
	}

	assert_eq!(
		(&Events[30]).get("ArgsText").and_then(Value::as_str),

		Some("menu:view/title:safe.menu")
	);

	assert_eq!(
		(&Events[31]).get("ArgsText").and_then(Value::as_str),

		Some("view:water:panel")
	);
}

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use LibraryExtension::Build;
