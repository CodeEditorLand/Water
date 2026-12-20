//! # Parity::Parity::UI: generated UI scenario and event receipt
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<Value, String>`: reads the recorded `ui/ok` and
//!   `ui/fail` event rows and the generated UI scenario plan, and writes
//!   `<WaterDir>/receipts/UI.json`.
//! - `MUST` derive the scenario plan from workbench contributions when a
//!   `UIScenarios.json` or `package.json` is found (`commands`, `menus` and
//!   `views`): a `package.json` at `<WaterDir>/Harness/Extension/package.json`,
//!   `<WaterDir>/UIScenarios.json`, or the recorded run's
//!   `serverRoot/extensions/water-probe/package.json` is preferred in that
//!   order.
//! - `MUST` report observed UI steps, surfaces, flows, PIDs and failure details
//!   sorted and unique, plus the generated scenario coverage (observed, missing
//!   and extra steps).
//! - `MUST` stay deterministic: no timestamps and sorted lists.
//! - Refuses a malformed events, scenario or package file (mechanism: `Result`
//!   naming the path).
//!
//! ## Limits
//!
//! - Reads recorded evidence; it does not execute the workbench.
//! - A scenario whose step was not recorded in `ui/*` is reported as missing,
//!   not failed.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde_json::{Value, json};

/// Runs the UI receipt pass and writes `<WaterDir>/receipts/UI.json`.
///
/// # Errors
///
/// Returns a path-prefixed parse error for malformed events, scenario or
/// package JSON, or the receipt write error.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let EventsPath = Core::Input::Events::Fn(WaterDir)?;

	let EventsValue = Hosted::JSON::Read(&EventsPath)
		.map_err(|Error| format!("{}: {Error}", EventsPath.display()))?;

	let Rows = Core::Input::Rows::Fn(&EventsPath, &EventsValue)?;

	let mut Steps:BTreeSet<String> = BTreeSet::new();

	let mut Surfaces:BTreeSet<String> = BTreeSet::new();

	let mut Flows:BTreeMap<String, u64> = BTreeMap::new();

	let mut Pids:BTreeSet<u64> = BTreeSet::new();

	let mut Ok_Count = 0u64;

	let mut Fail_Count = 0u64;

	let mut Failures:BTreeSet<(String, String, String, String)> =
		BTreeSet::new();

	for Row in Rows.iter() {
		let Flow = Row.get("Flow").and_then(Value::as_str).unwrap_or("");

		if !Flow.starts_with("ui/") {
			continue;
		}

		let Error = Row.get("Error").and_then(Value::as_bool).unwrap_or(false);

		if Error || Flow.contains("/fail") {
			Fail_Count += 1;
		} else {
			Ok_Count += 1;
		}

		*Flows.entry(Flow.to_string()).or_default() += 1;

		let Port = Row.get("Port").and_then(Value::as_str).unwrap_or("");

		if !Port.is_empty() {
			Surfaces.insert(Port.to_string());
		}

		if let Some(Pid) = Row.get("PID").and_then(Value::as_u64) {
			Pids.insert(Pid);
		}

		let Step =
			Row.get("Args").and_then(Value::as_str).unwrap_or("").to_string();

		let Stack = Row
			.get("Stack")
			.and_then(Value::as_array)
			.map(|Items| {
				Items
					.iter()
					.filter_map(|Item| Item.as_str())
					.collect::<Vec<&str>>()
			})
			.unwrap_or_default();

		let Name = if Step.is_empty() {
			Stack.first().copied().unwrap_or("").to_string()
		} else {
			Step
		};

		if !Name.is_empty() {
			Steps.insert(Name.clone());
		}

		if Error || Flow.contains("/fail") {
			let Text = Row
				.get("Result")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			Failures.insert((Name, Port.to_string(), Flow.to_string(), Text));
		}
	}

	let (Scenario_Source, Scenarios) = Scenarios_Of(WaterDir, &EventsValue)?;

	let Scenario_Ids:BTreeSet<String> = Scenarios
		.iter()
		.filter_map(|Item| {
			Item.get("Id").and_then(Value::as_str).map(str::to_string)
		})
		.collect();

	let Observed:BTreeSet<String> = Steps
		.iter()
		.filter(|Item| Scenario_Ids.contains(*Item))
		.cloned()
		.collect();

	let Missing:BTreeSet<String> =
		Scenario_Ids.difference(&Observed).cloned().collect();

	let Extra:BTreeSet<String> =
		Steps.difference(&Scenario_Ids).cloned().collect();

	let Value = json!({
		"counts": {
			"fail": Fail_Count,
			"missing": Missing.len(),
			"observed": Observed.len(),
			"ok": Ok_Count,
			"scenarios": Scenarios.len(),
			"steps": Steps.len(),
			"surfaces": Surfaces.len(),
		},
		"extra": Extra.iter().collect::<Vec<&String>>(),
		"failures": Failures
			.into_iter()
			.map(|(Step, Surface, Flow, Error)| json!({
				"Error": Error,
				"Flow": Flow,
				"Step": Step,
				"Surface": Surface,
			}))
			.collect::<Vec<Value>>(),
		"flows": Flows,
		"missing": Missing.iter().collect::<Vec<&String>>(),
		"observed": Observed.iter().collect::<Vec<&String>>(),
		"pids": Pids.iter().copied().collect::<Vec<u64>>(),
		"scenarios": Scenarios,
		"source": Scenario_Source,
		"steps": Steps.iter().collect::<Vec<&String>>(),
		"surfaces": Surfaces.iter().collect::<Vec<&String>>(),
	});

	Hosted::JSON::Write(&WaterDir.join("receipts").join("UI.json"), &Value)?;

	Ok(Value)
}

/// Loads generated scenarios from `UIScenarios.json` or a package's
/// `contributes` (`commands`, `menus`, `views`).
fn Scenarios_Of(
	WaterDir:&Path,

	Events:&Value,
) -> Result<(String, Vec<Value>), String> {
	for Candidate in [
		WaterDir.join("UIScenarios.json"),
		WaterDir.join("Harness").join("Extension").join("UIScenarios.json"),
		WaterDir.join("Harness").join("UIScenarios.json"),
	] {
		if Candidate.is_file() {
			let Value = Hosted::JSON::Read(&Candidate)
				.map_err(|Error| format!("{}: {Error}", Candidate.display()))?;

			let Items = Value
				.get("scenarios")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			return Ok((Candidate.display().to_string(), Items));
		}
	}

	let mut Packages:Vec<PathBuf> = vec![
		WaterDir.join("package.json"),
		WaterDir.join("Harness").join("Extension").join("package.json"),
		WaterDir.join("Harness").join("package.json"),
	];

	if let Some(ServerRoot) = Events
		.get("serverRoot")
		.and_then(Value::as_str)
		.filter(|Item| !Item.is_empty())
	{
		Packages.push(
			Path::new(ServerRoot)
				.join("extensions")
				.join("water-probe")
				.join("package.json"),
		);
	}

	for Candidate in Packages {
		if !Candidate.is_file() {
			continue;
		}

		let Value = Hosted::JSON::Read(&Candidate)
			.map_err(|Error| format!("{}: {Error}", Candidate.display()))?;

		return Ok((
			Candidate.display().to_string(),
			Scenarios_From_Package(&Value),
		));
	}

	Ok(("none".to_string(), Vec::new()))
}

/// Builds deterministic scenarios from `contributes.commands`, `menus` and
/// `views`.
pub fn Scenarios_From_Package(Package:&Value) -> Vec<Value> {
	let Contributes =
		Package.get("contributes").cloned().unwrap_or_else(|| json!({}));

	let mut Out:Vec<Value> = Vec::new();

	if let Some(Commands) =
		Contributes.get("commands").and_then(Value::as_array)
	{
		for Item in Commands.iter() {
			let Command = Item
				.get("command")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			if Command.is_empty() {
				continue;
			}

			let Title = Item
				.get("title")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			Out.push(json!({
				"Command": Command,
				"Id": format!("command:{Command}"),
				"Kind": "command",
				"Title": Title,
			}));
		}
	}

	if let Some(Menus) = Contributes.get("menus").and_then(Value::as_object) {
		for (Location, Items) in Menus.iter() {
			let Some(Items) = Items.as_array() else {
				continue;
			};

			for Item in Items.iter() {
				let Command = Item
					.get("command")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if Command.is_empty() {
					continue;
				}

				Out.push(json!({
					"Command": Command,
					"Id": format!("menu:{Location}:{Command}"),
					"Kind": "menu",
					"Menu": Location,
					"Title": Item
						.get("when")
						.and_then(Value::as_str)
						.unwrap_or(""),
				}));
			}
		}
	}

	if let Some(Views) = Contributes.get("views").and_then(Value::as_object) {
		for (Container, Items) in Views.iter() {
			let Some(Items) = Items.as_array() else {
				continue;
			};

			for Item in Items.iter() {
				let Id = Item.get("id").and_then(Value::as_str).unwrap_or("");

				if Id.is_empty() {
					continue;
				}

				let Command = format!("workbench.view.extension.{Container}");

				Out.push(json!({
					"Command": Command,
					"Container": Container,
					"Id": format!("view:{Container}:{Id}"),
					"Kind": "view",
					"Title": Item.get("name").and_then(Value::as_str).unwrap_or(""),
					"View": Id,
				}));
			}
		}
	}

	Out.sort_by(|Left, Right| {
		Left.get("Id")
			.and_then(Value::as_str)
			.cmp(&Right.get("Id").and_then(Value::as_str))
	});

	Out
}
