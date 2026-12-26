//! # LibraryExtension::Test::Synthetic::Synthetic::Typed_Args_Are_Synthesized_From_Fixture_API_Map: Typed_Args_Are_Synthesized_From_Fixture_API_Map
//!
//! ## Contract
//!
//! - Leaf `Synthetic::Typed_Args_Are_Synthesized_From_Fixture_API_Map` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = crate::Support::Fixture::Write_Dictionary::Fn(Dir.path());

	crate::Support::Fixture::Write_Policy::Fn(Dir.path());

	let Out = Dir.path().join("out");

	Build::Synthetic::Fn::Fn(
		&crate::Support::Path::Fixture_Schema::Fn(),

		&Dictionary,

		&Out,
	)
	.expect("synthetic build from fixture schema");

	let Results = crate::Support::Run::Run_Typed_Args::Fn(
		&Out,

		&[
			"VSCodeAPI/window/showInformationMessage",

			"VSCodeAPI/workspace/openTextDocument",

			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/window/showTextDocument",

			"VSCodeAPI/window/showQuickPick",

			"VSCodeAPI/chat/createChatParticipant",

			"VSCodeAPI/window/notInFixture",
		],
	);

	// string -> "water"; trailing optional ...items omitted.
	assert_eq!(
		Results["VSCodeAPI/window/showInformationMessage"],

		serde_json::json!(["water"])
	);

	// URI -> vscode.URI.file("/tmp/water-probe"); optional options omitted.
	assert_eq!(
		Results["VSCodeAPI/workspace/openTextDocument"],

		serde_json::json!([{
			"fsPath": "/tmp/water-probe",
			"path": "/tmp/water-probe",
			"scheme": "file"
		}])
	);

	// DocumentSelector -> "*"; provider object -> {}.
	assert_eq!(
		Results["VSCodeAPI/languages/registerHoverProvider"],

		serde_json::json!(["*", {}])
	);

	// TextDocument -> opened untitled probe document; optional column omitted.
	assert_eq!(
		Results["VSCodeAPI/window/showTextDocument"],

		serde_json::json!([{
			"kind": "TextDocument",
			"uri": {
				"path": "untitled:water-probe.ts",
				"scheme": "untitled"
			}
		}])
	);

	// string[] -> []; optional options omitted.
	assert_eq!(
		Results["VSCodeAPI/window/showQuickPick"],

		serde_json::json!([[]])
	);

	// ChatRequestHandler -> real callable function, not undefined/null.
	assert_eq!(
		Results["VSCodeAPI/chat/createChatParticipant"],

		serde_json::json!(["water", "__function__"])
	);

	// Method absent from the generated API map -> null so FuzzSurface falls
	// back to fuzzy samples.
	assert_eq!(
		Results["VSCodeAPI/window/notInFixture"],

		serde_json::Value::Null
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
