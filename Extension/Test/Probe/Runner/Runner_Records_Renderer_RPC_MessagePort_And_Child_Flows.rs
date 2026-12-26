//! # LibraryExtension::Test::Probe::Runner::Runner_Records_Renderer_RPC_MessagePort_And_Child_Flows: Runner_Records_Renderer_RPC_MessagePort_And_Child_Flows
//!
//! ## Contract
//!
//! - Leaf `Runner::Runner_Records_Renderer_RPC_MessagePort_And_Child_Flows` of
//!   `LibraryExtension::Test::Probe`; the parent router contract applies.

/// Runs the compiled runner against a recording native and fake host.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Probe = Dir.path().join("Probe.js");

	let Runner = Dir.path().join("Runner.js");

	let Preload = Dir.path().join("Preload.js");

	let Child = Dir.path().join("Child.js");

	std::fs::write(&Probe, crate::Support::Compiled::Probe_JS::Const)
		.expect("write Probe.js");

	std::fs::write(&Runner, crate::Support::Compiled::Runner_JS::Const)
		.expect("write Runner.js");

	std::fs::write(&Preload, crate::Support::Compiled::Preload_JS::Const)
		.expect("write Preload.js");

	std::fs::write(&Child, crate::Support::Compiled::Child_JS::Const)
		.expect("write Child.js");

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

	let Parent_Pid =
		Value.get("pid").and_then(Value::as_u64).expect("parent PID");

	// Renderer call under the active `flow/render` flow.
	assert!(
		!crate::Support::Helper::Matching::Fn(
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
		!crate::Support::Helper::Matching::Fn(
			Events,

			"ExtHostRPC/ExtHostCommands/ping",

			"flow/render",

			Some(Parent_Pid)
		)
		.is_empty(),

		"missing direct RPC event under flow/render"
	);

	// Nested RPC call inherits the renderer flow and stack from executeCommand.
	let Nested = crate::Support::Helper::Matching::Fn(
		Events,

		"ExtHostRPC/ExtHostCommands/ping",

		"flow/render",

		Some(Parent_Pid),
	)
	.into_iter()
	.find(|Each| {
		crate::Support::Helper::Stack::Fn(Each)
			.iter()
			.any(|Frame| Frame == "VSCodeAPI/commands/executeCommand")
	});

	assert!(Nested.is_some(), "nested RPC event missing renderer stack");

	// Remote RPC call.
	assert!(
		!crate::Support::Helper::Matching::Fn(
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
		!crate::Support::Helper::Matching::Fn(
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
		!crate::Support::Helper::Matching::Fn(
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
			Each.get("PID")
				.and_then(Value::as_u64)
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

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use LibraryExtension::Build;
