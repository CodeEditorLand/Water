//! # Parity::Parity::CrossProcess: cross-process flow ids and renderer/CDP variants
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<Value, String>`: reads the recorded events and
//!   their run metadata, plus the optional `Harness/CDP.json` CDP/renderer
//!   events target when present, and writes
//!   `<WaterDir>/receipts/CrossProcess.json`.
//! - `MUST` group events by `Flow` id and report each flow's event count, PIDs,
//!   process kinds and surfaces; a flow observed under more than one PID is
//!   counted as a cross-process flow id.
//! - `MUST` classify each event by process kind: `RPC` (`ExtHostRPC/*`),
//!   `Child` (`Node/child_process/*` or child flow ids), `Worker`
//!   (`Node/worker_threads/*`), `MessagePort` (`MessagePort` /
//!   `MessageChannel`), `CDP` (`CDP/*` / `Shock/*` / cdp flow), `Renderer`
//!   (`ui/*`, `VSCodeAPI/window/*`, `webview` surfaces) and `InProcess`
//!   otherwise.
//! - `MUST` report the renderer and CDP variants from the recorded targets and
//!   `port` metadata (from both event sources): targets matching an inspector
//!   port are the CDP variant, all other targets are the renderer/stream
//!   variant; missing metadata yields empty target lists and zero counts.
//! - `MUST` report `variants.CDP.flows` (sorted CDP flow ids) and
//!   `digests.cdpEvents` (the `Harness/CDP.json` digest, or `null` when that
//!   file is absent).
//! - `MUST` stay deterministic: sorted keys, lists and no timestamps.
//! - Refuses a malformed events file (mechanism: `Result` naming the path).
//!
//! ## Limits
//!
//! - Reads recorded evidence; it does not attach a CDP socket or start a
//!   renderer.
//! - A flow with one PID is not cross-process even if its port is RPC.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};

/// Runs the cross-process evidence pass and writes the receipt.
///
/// # Errors
///
/// Returns a path-prefixed parse error for malformed events JSON or the
/// receipt write error.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let EventsPath = Core::Input::Events::Fn(WaterDir)?;

	let EventsValue = Hosted::JSON::Read(&EventsPath)
		.map_err(|Error| format!("{}: {Error}", EventsPath.display()))?;

	let mut Rows = Core::Input::Rows::Fn(&EventsPath, &EventsValue)?;

	let Port_Meta =
		EventsValue.get("port").and_then(Value::as_u64).unwrap_or(0);

	let mut Targets = Targets_Of(&EventsValue);

	let CDPPath = WaterDir.join("Harness").join("CDP.json");

	let (CDPValue, CDPDigest) = if CDPPath.is_file() {
		let Value = Hosted::JSON::Read(&CDPPath)
			.map_err(|Error| format!("{}: {Error}", CDPPath.display()))?;

		let CDPRows = Core::Input::Rows::Fn(&CDPPath, &Value)?;

		Rows.extend(CDPRows);

		Targets.extend(Targets_Of(&Value));

		(Some(Value), Some(Hosted::Digest::File(&CDPPath)?))
	} else {
		(None, None)
	};

	Targets.sort();

	Targets.dedup();

	let mut Inspector_Ports:BBTreeSet<u64> = BBTreeSet::new();

	if Port_Meta > 0 {
		Inspector_Ports.insert(Port_Meta);
	}

	if let Some(Value) = CDPValue.as_ref() {
		let Port = Value.get("port").and_then(Value::as_u64).unwrap_or(0);

		if Port > 0 {
			Inspector_Ports.insert(Port);
		}
	}

	let mut Kinds:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Flow_Counts:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Flow_Pids:BBTreeMap<String, BBTreeSet<u64>> = BBTreeMap::new();

	let mut Flow_Kinds:BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	let mut Flow_Surfaces:BBTreeMap<String, BBTreeSet<String>> =
		BBTreeMap::new();

	let mut Pids:BBTreeSet<u64> = BBTreeSet::new();

	let mut Renderer_Flows:BBTreeSet<String> = BBTreeSet::new();

	let mut CDP_Flows:BBTreeSet<String> = BBTreeSet::new();

	let mut CDP_Events = 0u64;

	let mut Renderer_Events = 0u64;

	for Row in Rows.iter() {
		let Port = Row.get("Port").and_then(Value::as_str).unwrap_or("");

		let Flow = Row.get("Flow").and_then(Value::as_str).unwrap_or("");

		let Pid = Row.get("PID").and_then(Value::as_u64).unwrap_or(0);

		let Kind = Kind_Of(Port, Flow);

		*Kinds.entry(Kind.to_string()).or_default() += 1;

		Pids.insert(Pid);

		let Flow_Key = if Flow.is_empty() {
			"(empty)".to_string()
		} else {
			Flow.to_string()
		};

		*Flow_Counts.entry(Flow_Key.clone()).or_default() += 1;

		Flow_Pids.entry(Flow_Key.clone()).or_default().insert(Pid);

		Flow_Kinds
			.entry(Flow_Key.clone())
			.or_default()
			.insert(Kind.to_string());

		if !Port.is_empty() {
			Flow_Surfaces
				.entry(Flow_Key.clone())
				.or_default()
				.insert(Port.to_string());
		}

		if Kind == "Renderer" {
			Renderer_Events += 1;

			Renderer_Flows.insert(Flow_Key.clone());
		}

		if Kind == "CDP" {
			CDP_Events += 1;

			CDP_Flows.insert(Flow_Key);
		}
	}

	let Cross_Process:Vec<String> = Flow_Pids
		.iter()
		.filter(|(_, Set)| Set.len() > 1)
		.map(|(Flow, _)| Flow.clone())
		.collect();

	let Flows:Vec<Value> = Flow_Counts
		.iter()
		.map(|(Flow, Count)| {
			json!({
				"Events": Count,
				"Flow": Flow,
				"Kinds": Flow_Kinds
					.get(Flow)
					.map(|Set| Set.iter().collect::<Vec<&String>>())
					.unwrap_or_default(),
				"PIDs": Flow_Pids
					.get(Flow)
					.map(|Set| Set.iter().copied().collect::<Vec<u64>>())
					.unwrap_or_default(),
				"Surfaces": Flow_Surfaces
					.get(Flow)
					.map(|Set| Set.iter().collect::<Vec<&String>>())
					.unwrap_or_default(),
			})
		})
		.collect();

	let CDP_Targets:Vec<String> = Targets
		.iter()
		.filter(|Target| {
			Target_Port(Target)
				.is_some_and(|Port| Inspector_Ports.contains(&Port))
		})
		.cloned()
		.collect();

	let Renderer_Targets:Vec<String> = Targets
		.iter()
		.filter(|Target| {
			!Target_Port(Target)
				.is_some_and(|Port| Inspector_Ports.contains(&Port))
		})
		.cloned()
		.collect();

	let CDP_Port = if Port_Meta > 0 {
		Port_Meta
	} else {
		Inspector_Ports.iter().next().copied().unwrap_or(0)
	};

	let Counts = json!({
		"cdp": Kinds.get("CDP").copied().unwrap_or(0),
		"child": Kinds.get("Child").copied().unwrap_or(0),
		"crossProcessFlows": Cross_Process.len(),
		"events": Rows.len(),
		"flows": Flow_Counts.len(),
		"inprocess": Kinds.get("InProcess").copied().unwrap_or(0),
		"messageport": Kinds.get("MessagePort").copied().unwrap_or(0),
		"pids": Pids.len(),
		"renderer": Kinds.get("Renderer").copied().unwrap_or(0),
		"rpc": Kinds.get("RPC").copied().unwrap_or(0),
		"targets": Targets.len(),
		"worker": Kinds.get("Worker").copied().unwrap_or(0),
	});

	let Value = json!({
		"counts": Counts,
		"crossProcessFlows": Cross_Process,
		"digests": {
			"cdpEvents": CDPDigest,
			"events": Hosted::Digest::File(&EventsPath)?,
		},
		"flows": Flows,
		"variants": {
			"CDP": {
				"events": CDP_Events,
				"flows": CDP_Flows.iter().collect::<Vec<&String>>(),
				"port": CDP_Port,
				"targets": CDP_Targets,
			},
			"Renderer": {
				"events": Renderer_Events,
				"flows": Renderer_Flows.iter().collect::<Vec<&String>>(),
				"targets": Renderer_Targets,
			},
		},
	});

	Hosted::JSON::Write(
		&WaterDir.join("receipts").join("CrossProcess.json"),
		&Value,
	)?;

	Ok(Value)
}

/// Classifies one event row into its process kind.
fn Kind_Of(Port:&str, Flow:&str) -> &'static str {
	if Port.starts_with("ExtHostRPC/") {
		return "RPC";
	}

	if Port.starts_with("Node/child_process/")
		|| Flow.contains("child_process")
		|| Flow.contains("child/")
	{
		return "Child";
	}

	if Port.starts_with("Node/worker_threads/") {
		return "Worker";
	}

	if Port.contains("MessagePort") || Port.contains("MessageChannel") {
		return "MessagePort";
	}

	if Port.starts_with("CDP/")
		|| Port.starts_with("Shock/")
		|| Flow.contains("cdp/")
	{
		return "CDP";
	}

	if Flow.starts_with("ui/")
		|| Port.starts_with("VSCodeAPI/window/")
		|| Port.contains("webview")
	{
		return "Renderer";
	}

	"InProcess"
}

/// Sorted target URLs from the drained events metadata.
fn Targets_Of(Value:&Value) -> Vec<String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	if let Some(Targets) = Value.get("targets").and_then(Value::as_array) {
		for Item in Targets.iter() {
			if let Some(Text) = Item.as_str() {
				if !Text.is_empty() {
					Out.insert(Text.to_string());
				}
			}
		}
	}

	if Out.is_empty() {
		if let Some(Drained) = Value.get("drained").and_then(Value::as_array) {
			for Item in Drained.iter() {
				if let Some(Text) = Item.get("target").and_then(Value::as_str) {
					if !Text.is_empty() {
						Out.insert(Text.to_string());
					}
				}
			}
		}
	}

	Out.into_iter().collect()
}

/// Extracts the TCP port from a `ws://host:port/path` target URL.
fn Target_Port(Target:&str) -> Option<u64> {
	let Rest = Target
		.strip_prefix("ws://")
		.or_else(|| Target.strip_prefix("wss://"))
		.or_else(|| Target.strip_prefix("http://"))
		.or_else(|| Target.strip_prefix("https://"))?;

	let Authority = Rest.split('/').next().unwrap_or(Rest);

	let (_, Port) = Authority.rsplit_once(':')?;

	Port.parse::<u64>().ok()
}
