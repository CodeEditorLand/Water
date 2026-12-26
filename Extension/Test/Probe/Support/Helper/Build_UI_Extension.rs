//! # LibraryExtension::Test::Probe::Support::Helper::Build_UI_Extension: Build_UI_Extension

//! ## Contract
//!
//! - Leaf `Support::Helper::Build_UI_Extension` of
//!   `LibraryExtension::Test::Probe`; the parent router contract applies.

/// Writes a minimal Water dir (`Dictionary.json`, `Policy.json`, optional
/// `UI.json`), builds the extension into `Out`, and installs the compiled
/// `vscode` stub beside `extension.js`.
pub fn Fn(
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
		Hosted::JSON::Write::Fn(&WaterDir.join("UI.json"), Value)
			.expect("write UI.json");
	}

	let Out = Dir.join("Out");

	Build::Fn::Fn(&WaterDir, &Out).expect("build extension");

	let Stub = Out.join("node_modules").join("vscode");

	std::fs::create_dir_all(&Stub).expect("create vscode stub dir");

	std::fs::write(
		Stub.join("index.js"),

		crate::Support::Compiled::UI_VSCode_JS::Const,
	)
	.expect("write vscode stub");

	Out
}

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use LibraryExtension::Build;
