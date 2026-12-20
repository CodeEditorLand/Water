//! # Extension::Test::Probe: probe runner renderer, RPC, MessagePort and child contract
//!
//! ## Contract
//!
//! - Compiles `Addon/Probe.ts` and the `Test/Probe` runner, preload and child
//!   sources through `Compile::Probe!` (Rest at build time), writes them into a
//!   temporary directory and runs `node Runner.js Probe.js Preload.js Child.js`.
//! - `MUST` record the renderer (`VSCodeAPI/window/*`), RPC
//!   (`ExtHostRPC/*`), `MessagePort/postMessage` and `Node/child_process/fork`
//!   surfaces under the active `Flow`, propagate the renderer flow into nested
//!   RPC calls, and forward child-process rows over IPC with the child's PID
//!   under the same `flow/child` flow id.
//! - `MUST` fail when a surface, flow id or child PID propagation is missing
//!   (mechanism: `assert!`/`assert_eq!`).
//! - Compiles `Test/UI/Runner/Runner.ts` and `Test/UI/Vscode/Vscode.ts` through
//!   `Compile::Probe!`, builds the extension with `Extension::Build::Fn` so
//!   `UI.json` copies to `UIScenarios.json`, and runs
//!   `node Runner.js <extension.js>`; proves the driver loads deduped/sorted
//!   scenarios, skips unsafe commands and unknown kinds, drives at most 32
//!   safe scenarios with `Step = Scenario.Id` (view `Container` fallback
//!   included), records `ui/ok` rows on `VSCodeAPI/commands/executeCommand`,
//!   and falls back to the fixed UI sequence when no scenario table exists.
//!
//! ## Limits
//!
//! - Test harness only; it does not load `probe.node` or a real VS Code host.
//! - Requires `node` on `PATH`; it does not skip when `node` is absent.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use ::Extension::Build;

/// Tracks the UI runner source so cargo rebuilds when it changes.
const _UI_Runner_Source:&str = include_str!("UI/Runner/Runner.ts");

/// Tracks the UI vscode stub source so cargo rebuilds when it changes.
const _UI_Vscode_Source:&str = include_str!("UI/Vscode/Vscode.ts");

/// Compiled UI driver runner (Rest, build time).
const UI_Runner_JS:&str = Compile::Probe!("Test/UI/Runner/Runner.ts");

/// Compiled vscode stub for the UI driver test (Rest, build time).
const UI_Vscode_JS:&str = Compile::Probe!("Test/UI/Vscode/Vscode.ts");

/// Tracks the probe source so cargo rebuilds when it changes.
const _Probe_Source:&str = include_str!("../../Addon/Probe.ts");

/// Tracks the runner source so cargo rebuilds when it changes.
const _Runner_Source:&str = include_str!("Probe/Runner/Runner.ts");

/// Tracks the preload source so cargo rebuilds when it changes.
const _Preload_Source:&str = include_str!("Probe/Preload/Preload.ts");

/// Tracks the child source so cargo rebuilds when it changes.
const _Child_Source:&str = include_str!("Probe/Child/Child.ts");

/// Compiled probe bootstrap (Rest, build time).
const Probe_JS:&str = Compile::Probe!("../Addon/Probe.ts");

/// Compiled Node runner (Rest, build time).
const Runner_JS:&str = Compile::Probe!("Test/Probe/Runner/Runner.ts");

/// Compiled child preload (Rest, build time).
const Preload_JS:&str = Compile::Probe!("Test/Probe/Preload/Preload.ts");

/// Compiled child entry (Rest, build time).
const Child_JS:&str = Compile::Probe!("Test/Probe/Child/Child.ts");

/// Events whose `Port` and `Flow` match, optionally restricted to one `PID`.
fn Matching<'A>(
	Events:&'A [Value],
	Port:&str,
	Flow:&str,
	Pid:Option<u64>,
) -> Vec<&'A Value> {
	Events
		.iter()
		.filter(|Each| {
			Each.get("Port").and_then(Value::as_str) == Some(Port)
				&& Each.get("Flow").and_then(Value::as_str) == Some(Flow)
				&& Pid.is_none_or(|Wanted| {
					Each.get("PID").and_then(Value::as_u64) == Some(Wanted)
				})
		})
		.collect()
}

/// Stack strings of one event row.
fn Stack(Event:&Value) -> Vec<String> {
	Event
		.get("Stack")
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default()
}

/// Runs the compiled runner against a recording native and fake host.
#[test]
fn Runner_Records_Renderer_RPC_MessagePort_And_Child_Flows() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Probe = Dir.path().join("Probe.js");

	let Runner = Dir.path().join("Runner.js");

	let Preload = Dir.path().join("Preload.js");

	let Child = Dir.path().join("Child.js");

	std::fs::write(&Probe, Probe_JS).expect("write Probe.js");

	std::fs::write(&Runner, Runner_JS).expect("write Runner.js");

	std::fs::write(&Preload, Preload_JS).expect("write Preload.js");

	std::fs::write(&Child, Child_JS).expect("write Child.js");

	let Output = std::process::Command::new("node")
		.arg(&Runner)
		.arg(&Probe)
		.arg(&Preload)
		.arg(&Child)
		.current_dir(Dir.path())
		.env_remove("NODE_OPTIONS")
		.env_remove("WATER_ARMED")
		.env_remove("WATER_FLOW")
		.env_remove("WATER_PRELOAD_PATH")
		.env_remove("WATER_PROBE_JS")
		.output()
		.expect("run probe runner");

	assert!(
		Output.status.success(),
		"probe runner failed: {}",
		String::from_utf8_lossy(&Output.stderr)
	);

	let Text = String::from_utf8_lossy(&Output.stdout);

	let Value:Value =
		serde_json::from_str(Text.trim()).expect("runner emits JSON");

	let Events = Value
		.get("events")
		.and_then(Value::as_array)
		.expect("runner events array");

	let Parent_Pid = Value.get("pid").and_then(Value::as_u64).expect("parent PID");

	// Renderer call under the active `flow/render` flow.
	assert!(
		!Matching(
			Events,
			"VSCodeAPI/window/showInformationMessage",
			"flow/render",
			Some(Parent_Pid)
		)
		.is_empty(),
		"missing renderer event under flow/render"
	);

	// Direct RPC proxy call.
	assert!(
		!Matching(
			Events,
			"ExtHostRPC/ExtHostCommands/ping",
			"flow/render",
			Some(Parent_Pid)
		)
		.is_empty(),
		"missing direct RPC event under flow/render"
	);

	// Nested RPC call inherits the renderer flow and stack from executeCommand.
	let Nested = Matching(
		Events,
		"ExtHostRPC/ExtHostCommands/ping",
		"flow/render",
		Some(Parent_Pid),
	)
	.into_iter()
	.find(|Each| {
		Stack(Each).iter().any(|Frame| Frame == "VSCodeAPI/commands/executeCommand")
	});

	assert!(Nested.is_some(), "nested RPC event missing renderer stack");

	// Remote RPC call.
	assert!(
		!Matching(
			Events,
			"ExtHostRPC/MainThreadWindow/notify",
			"flow/render",
			Some(Parent_Pid)
		)
		.is_empty(),
		"missing remote RPC event under flow/render"
	);

	// MessagePort traffic.
	assert!(
		!Matching(
			Events,
			"MessagePort/postMessage",
			"flow/render",
			Some(Parent_Pid)
		)
		.is_empty(),
		"missing MessagePort event under flow/render"
	);

	// Parent side of the forked child process.
	assert!(
		!Matching(
			Events,
			"Node/child_process/fork",
			"flow/child",
			Some(Parent_Pid)
		)
		.is_empty(),
		"missing child_process fork event under flow/child"
	);

	// Child-process rows forwarded over IPC carry the child PID and inherited
	// flow id, proving the flow spans two processes.
	let Child_Events:Vec<&Value> = Events
		.iter()
		.filter(|Each| {
			Each.get("PID").and_then(Value::as_u64)
				.is_some_and(|Pid| Pid != Parent_Pid)
		})
		.collect();

	assert!(!Child_Events.is_empty(), "missing forwarded child events");

	for Event in Child_Events.iter() {
		assert_eq!(
			Event.get("Flow").and_then(Value::as_str),
			Some("flow/child"),
			"child event flow drifted: {Event}"
		);
	}

	let Child_Surfaces:BBTreeSet<String> = Child_Events
		.iter()
		.filter_map(|Each| Each.get("Port").and_then(Value::as_str))
		.map(str::to_string)
		.collect();

	assert!(
		Child_Surfaces.contains("Node/fs/readFileSync")
			|| Child_Surfaces.contains("Node/os/platform"),
		"child events missing wrapped builtin surfaces: {Child_Surfaces:?}"
	);

	let Flow_Pids:BBTreeSet<u64> = Events
		.iter()
		.filter(|Each| {
			Each.get("Flow").and_then(Value::as_str) == Some("flow/child")
		})
		.filter_map(|Each| Each.get("PID").and_then(Value::as_u64))
		.collect();

	assert!(
		Flow_Pids.len() >= 2 && Flow_Pids.contains(&Parent_Pid),
		"flow/child did not span parent and child PIDs: {Flow_Pids:?}"
	);
}

/// Writes a minimal Water dir (`Dictionary.json`, `Policy.json`, optional
/// `UI.json`), builds the extension into `Out`, and installs the compiled
/// `vscode` stub beside `extension.js`.
fn Build_UI_Extension(
	Dir:&std::path::Path,

	Scenarios:Option<&Value>,
) -> std::path::PathBuf {
	let WaterDir = Dir.join("Water");

	std::fs::create_dir_all(&WaterDir).expect("create water dir");

	std::fs::write(WaterDir.join("Dictionary.json"), "{\"surfaces\":[]}\n")
		.expect("write dictionary");

	std::fs::copy(
		std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Test/Fixtures/Policy.json"),

		WaterDir.join("Policy.json"),
	)
	.expect("copy policy fixture");

	if let Some(Value) = Scenarios {
		Hosted::JSON::Write(&WaterDir.join("UI.json"), Value)
			.expect("write UI.json");
	}

	let Out = Dir.join("Out");

	Build::Fn(&WaterDir, &Out).expect("build extension");

	let Stub = Out.join("node_modules").join("vscode");

	std::fs::create_dir_all(&Stub).expect("create vscode stub dir");

	std::fs::write(Stub.join("index.js"), UI_Vscode_JS)
		.expect("write vscode stub");

	Out
}

/// Runs the compiled UI runner against `Out/extension.js` and parses its JSON.
fn Run_UI_Runner(Dir:&std::path::Path, Out:&std::path::Path) -> Value {
	let Runner = Dir.join("UIRunner.js");

	std::fs::write(&Runner, UI_Runner_JS).expect("write UI runner");

	let Output = std::process::Command::new("node")
		.arg(&Runner)
		.arg(Out.join("extension.js"))
		.current_dir(Dir)
		.env_remove("NODE_OPTIONS")
		.output()
		.expect("run UI runner");

	assert!(
		Output.status.success(),
		"UI runner failed: {}",
		String::from_utf8_lossy(&Output.stderr)
	);

	serde_json::from_str(String::from_utf8_lossy(&Output.stdout).trim())
		.expect("UI runner emits JSON")
}

/// Proves the built extension consumes the copied `UIScenarios.json`: dedupes
/// and sorts by `Id`, skips unsafe commands and unknown kinds, drives at most
/// 32 safe scenarios with `Step = Scenario.Id` (menu `Command` and view
/// `Container` fallback), and records one `ui/ok` row per driven scenario.
#[test]
fn UI_Driver_Consumes_Copied_Scenarios_Bounded_And_Records_Steps() {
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

	// Duplicate Id later in the file; the first occurrence must win.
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

	let Out = Build_UI_Extension(Dir.path(), Some(&Table));

	assert!(
		Out.join("UIScenarios.json").is_file(),
		"build copies UI.json to UIScenarios.json"
	);

	let Result = Run_UI_Runner(Dir.path(), &Out);

	let Loaded = Result
		.get("loaded")
		.and_then(Value::as_array)
		.expect("loaded array");

	let Ids:Vec<String> = Loaded
		.iter()
		.map(|Item| {
			Item.get("Id")
				.and_then(Value::as_str)
				.expect("loaded id")
				.to_string()
		})
		.collect();

	assert_eq!(Ids.len(), 36, "unique scenarios loaded: {Ids:?}");

	let mut Sorted = Ids.clone();

	Sorted.sort();

	Sorted.dedup();

	assert_eq!(Ids, Sorted, "loaded scenarios are deduped and sorted by Id");

	let First = Loaded
		.iter()
		.find(|Item| {
			Item.get("Id").and_then(Value::as_str) == Some("command:safe.00")
		})
		.expect("safe.00 loaded");

	assert_eq!(
		First.get("Title").and_then(Value::as_str),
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

	let Events = Result
		.get("events")
		.and_then(Value::as_array)
		.expect("events array");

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

		let Stack = Event
			.get("Stack")
			.and_then(Value::as_array)
			.expect("stack array");

		assert_eq!(
			Stack.first().and_then(Value::as_str),
			Some(Step.as_str()),
			"recorded stack carries the scenario Id"
		);
	}

	let Menu_Event = &Events[30];

	assert_eq!(
		Menu_Event.get("ArgsText").and_then(Value::as_str),
		Some("menu:view/title:safe.menu")
	);

	let View_Event = &Events[31];

	assert_eq!(
		View_Event.get("ArgsText").and_then(Value::as_str),
		Some("view:water:panel")
	);
}

/// Proves the built extension falls back to the fixed UI sequence when no
/// `UIScenarios.json` is present.
#[test]
fn UI_Driver_Falls_Back_To_Fixed_Sequence_Without_Scenarios() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Out = Build_UI_Extension(Dir.path(), None);

	assert!(
		!Out.join("UIScenarios.json").exists(),
		"no scenario table copied"
	);

	let Result = Run_UI_Runner(Dir.path(), &Out);

	let Loaded = Result
		.get("loaded")
		.and_then(Value::as_array)
		.expect("loaded array");

	assert!(Loaded.is_empty(), "no scenarios loaded");

	let Steps:Vec<String> = Result
		.get("steps")
		.and_then(Value::as_array)
		.expect("steps array")
		.iter()
		.map(|Item| Item.as_str().expect("step").to_string())
		.collect();

	assert_eq!(Steps.len(), 22, "fixed fallback sequence length: {Steps:?}");

	assert_eq!(Steps.first().map(String::as_str), Some("open:ok"));

	assert_eq!(Steps.last().map(String::as_str), Some("close_all:ok"));

	assert!(
		Steps.iter().all(|Item| Item.ends_with(":ok")),
		"all fallback steps succeed: {Steps:?}"
	);
}
