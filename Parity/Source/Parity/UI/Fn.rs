//! # Parity::Parity::UI::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Parity::Parity::UI`; the parent router contract applies.

/// Runs the UI receipt pass and writes `<WaterDir>/receipts/UI.json`.
///
/// # Errors
///
/// Returns a path-prefixed parse error for malformed events, scenario or
/// package JSON, or the receipt write error.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let EventsPath = Core::Input::Events::Events::Fn(WaterDir)?;

	let EventsValue = Hosted::JSON::Read::Fn(&EventsPath)
		.map_err(|Error| format!("{}: {Error}", EventsPath.display()))?;

	let Rows = Core::Input::Events::Rows::Fn(&EventsPath, &EventsValue)?;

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

	let (Scenario_Source, Scenarios) =
		Scenarios_Of::Fn(WaterDir, &EventsValue)?;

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

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use super::Scenarios::Scenarios_Of;
