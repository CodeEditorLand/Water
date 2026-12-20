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
