//! # LibraryExtension::Test::Synthetic::Synthetic::Fixture_Schema_Drives_Generated_Output: Fixture_Schema_Drives_Generated_Output
//!
//! ## Contract
//!
//! - Leaf `Synthetic::Fixture_Schema_Drives_Generated_Output` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

#[test]
fn Fn() {

	let Model = crate::Support::Model::Fixture_Model::Fn();

	let Expected = crate::Support::Model::Expected_Methods::Fn(&Model);

	assert_eq!(
		Expected,

		vec![
			"registerCodeActionsProvider",

			"registerDocumentPasteEditProvider",

			"registerInlineCompletionItemProvider",

			"registerDocumentDropEditProvider"
		]
	);

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = crate::Support::Fixture::Write_Dictionary::Fn(Dir.path());

	crate::Support::Fixture::Write_Policy::Fn(Dir.path());

	let Out = Dir.path().join("out");

	assert_eq!(
		Synthetic::Fn::Fn(&Model, &Dictionary, &Out)
			.expect("fixture synthetic package writes"),

		4
	);

	let Extension_Text = std::fs::read_to_string(Out.join("extension.js"))
		.expect("read extension.js");

	crate::Support::Assert::Assert_Js_Parses::Fn(&Extension_Text);

	let FuzzSkip = crate::Support::Fixture::Policy_JSON::Fn(&Out);

	assert_eq!(
		crate::Support::Fixture::FuzzSkip_Surfaces::Fn(&FuzzSkip),

		vec!["VSCodeAPI/env/openExternal"]
	);

	assert_eq!(
		crate::Support::Fixture::Fuzzable_Surfaces::Fn(&FuzzSkip),

		vec![
			"VSCodeAPI/commands/executeCommand",

			"VSCodeAPI/window/activeTextEditor"
		]
	);

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(&FuzzSkip, "Mock"),

		vec![
			"VSCodeAPI/window/showInputBox",

			"VSCodeAPI/window/showOpenDialog",

			"VSCodeAPI/window/showQuickPick",

			"VSCodeAPI/window/showSaveDialog",

			"VSCodeAPI/window/showWorkspaceFolderPick"
		]
	);

	assert_eq!(
		crate::Support::Fixture::Strategy_Entry_Surfaces::Fn(
			&FuzzSkip, "Sandbox"
		),

		vec!["VSCodeAPI/workspace/applyEdit"]
	);

	let Package_Text = std::fs::read_to_string(Out.join("package.json"))
		.expect("read package.json");

	assert!(Extension_Text.contains(
		"VSCode.languages.registerCodeActionsProvider(\"*\", \
		 __WaterSyntheticProvider(\"vscode.CodeActionProvider\")"
	));

	assert!(Extension_Text.contains(
		"VSCode.languages.registerDocumentPasteEditProvider(\"*\", \
		 __WaterSyntheticProvider(\"vscode.DocumentPasteEditProvider\")"
	));

	assert!(Extension_Text.contains(
		"VSCode.languages.registerInlineCompletionItemProvider(\"*\", \
		 __WaterSyntheticProvider(\"vscode.InlineCompletionItemProvider\")"
	));

	assert!(Extension_Text.contains(
		"VSCode.languages.registerDocumentDropEditProvider(\"*\", \
		 __WaterSyntheticProvider(\"vscode.DocumentDropEditProvider\")"
	));

	// Near-duplicate names absent from the fixture must not be invented.
	for Absent in [
		"registerCodeActionProvider",

		"registerInlineCompletionsProvider",

		"registerDocumentOnDropEditProvider",

		"registerHoverProvider",
	] {
		assert!(
			!crate::Support::Assert::Register_Provider_Tokens::Fn(
				&Extension_Text
			)
			.contains(Absent),

			"extension.js invented {Absent}"
		);

		assert!(
			!crate::Support::Assert::Register_Provider_Tokens::Fn(
				&Package_Text
			)
			.contains(Absent),

			"package.json invented {Absent}"
		);
	}

	let Package:serde_json::Value = serde_json::from_str(&Package_Text)
		.expect("package.json is valid JSON");

	let Commands = crate::Support::Fixture::Package_Commands::Fn(&Package);

	for Name in &Expected {
		assert!(Commands.contains(&format!("waterProbe.call.{Name}")));
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
