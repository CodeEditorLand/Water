//! # Parity::Parity::UI: generated UI scenario and event receipt
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<Value, String>`: reads the recorded `ui/ok` and
//!   `ui/fail` event rows and the generated UI scenario plan, and writes
//!   `<WaterDir>/receipts/UI.json`.
//! - `Generate(Repo, WaterDir) -> Result<Value, String>`: walks
//!   `<Repo>/extensions/*/package.json` contribution manifests, derives one
//!   scenario per unique `command`/`menu`/`view` id, sorts by `ID`, dedupes by
//!   `ID`, and writes `<WaterDir>/UI.json` as `{counts, scenarios, source}`;
//!   `counts` reports unique `commands`, `menus`, `views` and `scenarios`.
//! - `MUST` derive the scenario plan from the generated `<WaterDir>/UI.json`
//!   first, then a `UIScenarios.json` or `package.json` fallback (`commands`,
//!   `menus` and `views`): `UI.json`, `UIScenarios.json`,
//!   `Harness/Extension/UIScenarios.json`, `Harness/UIScenarios.json`, then
//!   `<WaterDir>/package.json`, `Harness/Extension/package.json`,
//!   `Harness/package.json`, or the recorded run's
//!   `serverRoot/extensions/water-probe/package.json` in that order.
//! - `MUST` report observed UI steps, surfaces, flows, PIDs and failure details
//!   sorted and unique, plus the generated scenario coverage (observed, missing
//!   and extra steps).
//! - `MUST` stay deterministic: no timestamps and sorted lists.
//! - `MUST` serialise `source` with forward slashes so the same tree yields the
//!   same `UI.json` and receipt bytes on every host.
//! - Refuses a malformed events, scenario or package file (mechanism: `Result`
//!   naming the path).
//!
//! ## Limits
//!
//! - Reads recorded evidence; it does not execute the workbench.
//! - A scenario whose step was not recorded in `ui/*` is reported as missing,
//!   not failed.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

/// A path as portable serialized text: a Windows verbatim `\\?\` prefix is
/// dropped and separators are forward slashes on every host.
fn Slashed(Path:&Path) -> String {

	let Text = Path.to_string_lossy();

	let Plain = match Text.strip_prefix(r"\\?\UNC\") {
		Some(Rest) => format!(r"\\{}", Rest),

		None => Text.strip_prefix(r"\\?\").unwrap_or(Text.as_ref()).to_string(),
	};

	Plain.replace('\\', "/")
}

/// Runs the UI receipt pass and writes `<WaterDir>/receipts/UI.json`.
///
/// # Errors
///
/// Returns a path-prefixed parse error for malformed events, scenario or
/// package JSON, or the receipt write error.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let EventsPath = Core::Input::Events::Fn(WaterDir)?;

	let EventsValue = Hosted::JSON::Read::Fn(&EventsPath)
		.map_err(|Error| format!("{}: {Error}", EventsPath.display()))?;

	let Rows = Core::Input::Rows::Fn(&EventsPath, &EventsValue)?;

	let mut Steps:BBTreeSet<String> = BBTreeSet::new();

	let mut Surfaces:BBTreeSet<String> = BBTreeSet::new();

	let mut Flows:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Pids:BBTreeSet<u64> = BBTreeSet::new();

	let mut Ok_Count = 0u64;

	let mut Fail_Count = 0u64;

	let mut Failures:BBTreeSet<(String, String, String, String)> =
		BBTreeSet::new();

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
			Failures.insert((
				Name,

				Port.to_string(),

				Flow.to_string(),

				Row.get("Result")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			));
		}
	}

	let (Scenario_Source, Scenarios) = Scenarios_Of(WaterDir, &EventsValue)?;

	let Scenario_IDs:BBTreeSet<String> = Scenarios
		.iter()
		.filter_map(|Item| {
			Item.get("Id").and_then(Value::as_str).map(str::to_string)
		})
		.collect();

	let Observed:BBTreeSet<String> = Steps
		.iter()
		.filter(|Item| Scenario_IDs.contains(*Item))
		.cloned()
		.collect();

	let Missing:BBTreeSet<String> =
		Scenario_IDs.difference(&Observed).cloned().collect();

	let Extra:BBTreeSet<String> =
		Steps.difference(&Scenario_IDs).cloned().collect();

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

	Hosted::JSON::Write::Fn(
		&WaterDir.join("receipts").join("UI.json"),

		&Value,
	)?;

	Ok(Value)
}

/// Generates deterministic UI scenarios from `<Repo>/extensions/*/package.json`
/// contribution manifests and writes `<WaterDir>/UI.json`.
///
/// Scenarios are deduplicated by `ID` and sorted by `ID`; `counts` reports the
/// unique `commands`, `menus`, `views` and total `scenarios`.
///
/// # Errors
///
/// Returns a path-prefixed parse error for a malformed extension
/// `package.json`, or the write error of `Hosted::JSON::Write`.
pub fn Generate(Repo:&Path, WaterDir:&Path) -> Result<Value, String> {

	let Extensions = Repo.join("extensions");

	let mut By_ID:BBTreeMap<String, Value> = BBTreeMap::new();

	for Entry in Hosted::Walk::Entries::Fn(&Extensions) {
		let PackagePath = Entry.join("package.json");

		if !PackagePath.is_file() {
			continue;
		}

		let Package = Hosted::JSON::Read::Fn(&PackagePath)
			.map_err(|Error| format!("{}: {Error}", PackagePath.display()))?;

		for Scenario in Scenarios_From_Package(&Package) {
			let Some(ID) =
				Scenario.get("Id").and_then(Value::as_str).map(str::to_string)

			else {
				continue;
			};

			By_ID.entry(ID).or_insert(Scenario);
		}
	}

	let Scenarios:Vec<Value> = By_ID.into_values().collect();

	let mut Commands = 0u64;

	let mut Menus = 0u64;

	let mut Views = 0u64;

	for Scenario in Scenarios.iter() {
		match Scenario.get("Kind").and_then(Value::as_str).unwrap_or("") {
			"command" => Commands += 1,

			"menu" => Menus += 1,

			"view" => Views += 1,

			_ => {},
		}
	}

	let Value = json!({
		"counts": {
			"commands": Commands,
			"menus": Menus,
			"scenarios": Scenarios.len(),
			"views": Views,
		},
		"scenarios": Scenarios,
		"source": Slashed(&Extensions),
	});

	Hosted::JSON::Write::Fn(&WaterDir.join("UI.json"), &Value)?;

	Ok(Value)
}

/// Loads generated scenarios from `UI.json`, `UIScenarios.json` or a package's
/// `contributes` (`commands`, `menus`, `views`).
fn Scenarios_Of(
	WaterDir:&Path,

	Events:&Value,
) -> Result<(String, Vec<Value>), String> {

	for Candidate in [
		WaterDir.join("UI.json"),

		WaterDir.join("UIScenarios.json"),

		WaterDir.join("Harness").join("Extension").join("UIScenarios.json"),

		WaterDir.join("Harness").join("UIScenarios.json"),
	] {
		if Candidate.is_file() {
			let Value = Hosted::JSON::Read::Fn(&Candidate)
				.map_err(|Error| format!("{}: {Error}", Candidate.display()))?;

			let Items = Value
				.get("scenarios")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			return Ok((Slashed(&Candidate), Items));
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

		let Value = Hosted::JSON::Read::Fn(&Candidate)
			.map_err(|Error| format!("{}: {Error}", Candidate.display()))?;

		return Ok((Slashed(&Candidate), Scenarios_From_Package(&Value)));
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

			Out.push(json!({
				"Command": Command,
				"Id": format!("command:{Command}"),
				"Kind": "command",
				"Title": Item
				.get("title")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),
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
				let ID = Item.get("id").and_then(Value::as_str).unwrap_or("");

				if ID.is_empty() {
					continue;
				}

				Out.push(json!({
					"Command": format!("workbench.view.extension.{Container}"),
					"Container": Container,
					"Id": format!("view:{Container}:{ID}"),
					"Kind": "view",
					"Title": Item.get("name").and_then(Value::as_str).unwrap_or(""),
					"View": ID,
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
