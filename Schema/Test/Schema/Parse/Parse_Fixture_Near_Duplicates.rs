//! # Schema::Test::Schema::Parse::Parse_Fixture_Near_Duplicates: Parse_Fixture_Near_Duplicates
//!
//! ## Contract
//!
//! - Leaf `Parse::Parse_Fixture_Near_Duplicates` of `Schema::Test::Schema`; the
//!   parent router contract applies.

/// Asserts fixture near-duplicates keep exact names and targets distinct.
#[test]
fn Fn() {

	let Model = Schema::Parse::Fn(
		&crate::Support::Fixture::Fn("languageFeatures.ts"),

		&crate::Support::Fixture::Fn("extHost.api.impl.ts"),
	)
	.expect("fixture files parse");

	assert_eq!(Model.Interfaces.len(), 1);

	let Interface = &Model.Interfaces[0];

	assert_eq!(Interface.Name, "ILanguageFeaturesService");

	assert_eq!(
		Interface
			.Fields
			.iter()
			.map(|Field| Field.Name.as_str())
			.collect::<Vec<_>>(),

		vec!["hoverProvider", "codeActionProvider", "documentDropEditProvider"]
	);

	assert_eq!(Interface.Methods.len(), 1);

	assert_eq!(Interface.Methods[0].Name, "setNotebookTypeResolver");

	assert_eq!(Model.Methods.len(), 4);

	let MethodNames:Vec<&str> =
		Model.Methods.iter().map(|Method| Method.Name.as_str()).collect();

	assert_eq!(
		MethodNames,

		vec![
			"registerCodeActionsProvider",

			"registerDocumentPasteEditProvider",

			"registerInlineCompletionItemProvider",

			"registerDocumentDropEditProvider"
		]
	);

	let Paste = Model
		.Methods
		.iter()
		.find(|Method| Method.Name == "registerDocumentPasteEditProvider")
		.expect("arrow-function property parsed as method");

	assert!(Paste.Signature.starts_with(
		"registerDocumentPasteEditProvider(selector: vscode.DocumentSelector"
	));

	assert_eq!(
		Paste.Target,

		vec!["registerDocumentPasteEditProvider".to_string()]
	);

	assert_eq!(
		Model
			.Methods
			.iter()
			.find(|Method| Method.Name == "registerCodeActionsProvider")
			.expect("method")
			.Target,

		vec!["registerCodeActionProvider".to_string()]
	);

	assert_eq!(
		Model
			.Methods
			.iter()
			.find(|Method| {
				Method.Name == "registerInlineCompletionItemProvider"
			})
			.expect("method")
			.Target,

		vec!["registerInlineCompletionsProvider".to_string()]
	);

	assert_eq!(
		Model
			.Methods
			.iter()
			.find(|Method| Method.Name == "registerDocumentDropEditProvider")
			.expect("method")
			.Target,

		vec!["registerDocumentOnDropEditProvider".to_string()]
	);
}

use std::path::{Path, PathBuf};

use Schema::Schema;
