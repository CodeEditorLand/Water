//! # LibraryExtension::Test::Probe::Support::Helper::Run_UI_Runner: Run_UI_Runner

//! ## Contract
//!
//! - Leaf `Support::Helper::Run_UI_Runner` of `LibraryExtension::Test::Probe`;
//!   the parent router contract applies.

/// Runs the compiled UI runner against `Out/extension.js` and parses its JSON.
pub fn Fn(Dir:&std::path::Path, Out:&std::path::Path) -> Value {

	let Runner = Dir.join("UIRunner.js");

	std::fs::write(&Runner, crate::Support::Compiled::UI_Runner_JS::Const)
		.expect("write UI runner");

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

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use LibraryExtension::Build;
