//! # Environment::Environment::Tests::Extension_Manifest_Records_Roles_And_Roots: extension manifest
//!
//! ## Contract
//!
//! - Checks the `extension` manifest fields and absence of `tsconfig.json`.
//!
//! ## Limits
//!
//! - Offline path only; no pnpm install is run.

/// Checks the `extension` manifest fields and absence of `tsconfig.json`.
#[test]
fn Fn() {

	let Root = Scratch("extension");

	let Editor = Root.join("Editor");

	File::Ensure::Fn(&Editor).unwrap();

	JSON::Write::Fn(
		&Editor.join("package.json"),

		&serde_json::json!({ "dependencies": { "minimist": "^1.2.8" } }),
	)
	.unwrap();

	let Out = Root.join("Out");

	assert_eq!(super::super::Fn(&Editor, &Out, "extension"), Ok(0));

	let Manifest:serde_json::Value =
		JSON::Read::Fn(&Out.join("Manifest.json")).unwrap();

	assert_eq!(Manifest["role"].as_str(), Some("extension"));

	assert_eq!(
		Manifest["roles"],

		serde_json::json!(["production", "development", "extension"])
	);

	assert!(Manifest["roots"].is_object());

	assert_eq!(Manifest["rootCount"].as_u64(), Some(0));

	assert_eq!(Manifest["ephemeral"].as_bool(), Some(true));

	assert!(Out.join("package.json").is_file());

	assert!(!Out.join("tsconfig.json").exists());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{File, JSON};

use super::Scratch::Fn as Scratch;
