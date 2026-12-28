//! # LibraryExtension::Test::Synthetic::Support::Run::Run_Typed_Args: Run_Typed_Args

//! ## Contract
//!
//! - Leaf `Support::Run::Run_Typed_Args` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Installs the `vscode` stub into `Out/node_modules`, runs the typed-args
/// harness with `node` for `Surfaces`, and parses its JSON output.
pub fn Fn(Out:&Path, Surfaces:&[&str]) -> serde_json::Value {

	let Stub = Out.join("node_modules").join("vscode");

	std::fs::create_dir_all(&Stub).expect("create vscode stub dir");

	std::fs::copy(
		crate::Support::Path::Fixture_VSCode_Stub::Fn(),

		Stub.join("index.js"),
	)
	.expect("copy vscode stub");

	let Output = std::process::Command::new("node")
		.arg(crate::Support::Path::Fixture_Typed_Args_Harness::Fn())
		.arg(Out.join("extension.js"))
		.args(Surfaces)
		.output()
		.expect("run typed-args node harness");

	assert!(
		Output.status.success(),

		"node typed-args harness failed: {}",

		String::from_utf8_lossy(&Output.stderr)
	);

	let Text = String::from_utf8_lossy(&Output.stdout);

	serde_json::from_str(Text.trim()).expect("typed args JSON")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
