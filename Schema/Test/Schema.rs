//! # WaterSchema::Test::Schema: parser contract
//!
//! ## What this is
//!
//! Tests the AST parser against both the vendored VS Code files and a small
//! fixture: exact interface fields, exact `languages.register*Provider`
//! method names, near-duplicates kept distinct, and the written `schema.json`.
//!
//! ## What it refuses
//!
//! - Any count, name or shape that does not match VS Code: the test fails.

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

use std::path::{Path, PathBuf};

use WaterSchema::Schema;

fn Repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }

fn Real_Features() -> PathBuf {
	Repo().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/\
		 languageFeatures.ts",
	)
}

fn Real_ExtHost() -> PathBuf {
	Repo().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/\
		 extHost.api.impl.ts",
	)
}

fn Real_Dts() -> PathBuf {
	Repo().join("Dependency/Microsoft/Dependency/Editor/src/vscode-dts/vscode.d.ts")
}

fn Fixture(Name:&str) -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("Test/Fixtures").join(Name)
}

#[test]
fn Parse_Real_VSCode_Files() {
	let Model = Schema::Parse::Fn(&Real_Features(), &Real_ExtHost())
		.expect("vendored VS Code files parse");

	assert_eq!(Model.Interfaces.len(), 1);

	let Interface = &Model.Interfaces[0];

	assert_eq!(Interface.Name, "ILanguageFeaturesService");

	assert_eq!(Interface.Fields.len(), 32);

	assert_eq!(Interface.Methods.len(), 1);

	assert_eq!(Interface.Methods[0].Name, "setNotebookTypeResolver");

	assert_eq!(
		Interface.Methods[0].Signature,
		"setNotebookTypeResolver(resolver: NotebookInfoResolver | undefined): \
		 void"
	);

	let Hover = Interface
		.Fields
		.iter()
		.find(|Field| Field.Name == "hoverProvider")
		.expect("hoverProvider field");

	assert_eq!(Hover.Type, "LanguageFeatureRegistry<HoverProvider>");

	assert!(Hover.Readonly);

	assert!(Interface.Fields.iter().all(|Field| {
		Field.Readonly && Field.Type.starts_with("LanguageFeatureRegistry<")
	}));

	let FieldNames:Vec<&str> =
		Interface.Fields.iter().map(|Field| Field.Name.as_str()).collect();

	for Expected in [
		"referenceProvider",
		"definitionProvider",
		"typeDefinitionProvider",
		"declarationProvider",
		"implementationProvider",
		"codeActionProvider",
		"documentPasteEditProvider",
		"renameProvider",
		"newSymbolNamesProvider",
		"documentFormattingEditProvider",
		"documentRangeFormattingEditProvider",
		"onTypeFormattingEditProvider",
		"documentSymbolProvider",
		"structuralDiffProvider",
		"inlayHintsProvider",
		"colorProvider",
		"codeLensProvider",
		"signatureHelpProvider",
		"hoverProvider",
		"documentHighlightProvider",
		"multiDocumentHighlightProvider",
		"documentRangeSemanticTokensProvider",
		"documentSemanticTokensProvider",
		"selectionRangeProvider",
		"foldingRangeProvider",
		"linkProvider",
		"inlineCompletionsProvider",
		"completionProvider",
		"linkedEditingRangeProvider",
		"inlineValuesProvider",
		"evaluatableExpressionProvider",
		"documentDropEditProvider",
	] {
		assert!(
			FieldNames.contains(&Expected),
			"missing interface field {Expected}"
		);
	}

	assert!(!FieldNames.contains(&"_serviceBrand"));

	assert_eq!(Model.Methods.len(), 35);

	let MethodNames:Vec<&str> =
		Model.Methods.iter().map(|Method| Method.Name.as_str()).collect();

	assert!(MethodNames.contains(&"registerCodeActionsProvider"));

	assert!(MethodNames.contains(&"registerInlineCompletionItemProvider"));

	assert!(MethodNames.contains(&"registerDocumentDropEditProvider"));

	// The singular/plural pairs stay distinct: the public `languages` method
	// and the `extHostLanguageFeatures` target are both recorded verbatim.
	assert!(!MethodNames.contains(&"registerCodeActionProvider"));

	assert!(!MethodNames.contains(&"registerInlineCompletionsProvider"));

	assert!(!MethodNames.contains(&"registerDocumentOnDropEditProvider"));

	let CodeActions = Model
		.Methods
		.iter()
		.find(|Method| Method.Name == "registerCodeActionsProvider")
		.expect("registerCodeActionsProvider method");

	assert_eq!(
		CodeActions.Targets,
		vec!["registerCodeActionProvider".to_string()]
	);

	let InlineCompletions = Model
		.Methods
		.iter()
		.find(|Method| Method.Name == "registerInlineCompletionItemProvider")
		.expect("registerInlineCompletionItemProvider method");

	assert_eq!(
		InlineCompletions.Targets,
		vec!["registerInlineCompletionsProvider".to_string()]
	);

	let DocumentDrop = Model
		.Methods
		.iter()
		.find(|Method| Method.Name == "registerDocumentDropEditProvider")
		.expect("registerDocumentDropEditProvider method");

	assert_eq!(
		DocumentDrop.Targets,
		vec!["registerDocumentOnDropEditProvider".to_string()]
	);

	assert!(Model.Methods.iter().all(|Method| {
		Method.Namespace == "languages"
			&& Method.Name.starts_with("register")
			&& Method.Name.ends_with("Provider")
			&& Method.Signature.starts_with(&format!("{}(", Method.Name))
			&& !Method.Targets.is_empty()
	}));

	// No duplicate method names.
	let mut Unique = MethodNames.clone();

	Unique.sort_unstable();

	Unique.dedup();

	assert_eq!(Unique.len(), MethodNames.len());
}

#[test]
fn Parse_Fixture_Near_Duplicates() {
	let Model = Schema::Parse::Fn(
		&Fixture("languageFeatures.ts"),
		&Fixture("extHost.api.impl.ts"),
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
		Paste.Targets,
		vec!["registerDocumentPasteEditProvider".to_string()]
	);

	assert_eq!(
		Model
			.Methods
			.iter()
			.find(|Method| Method.Name == "registerCodeActionsProvider")
			.expect("method")
			.Targets,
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
			.Targets,
		vec!["registerInlineCompletionsProvider".to_string()]
	);

	assert_eq!(
		Model
			.Methods
			.iter()
			.find(|Method| Method.Name == "registerDocumentDropEditProvider")
			.expect("method")
			.Targets,
		vec!["registerDocumentOnDropEditProvider".to_string()]
	);
}

#[test]
fn Write_Schema_Json() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Count = Schema::Fn(&Real_Features(), &Real_ExtHost(), Dir.path())
		.expect("schema.json written");

	assert_eq!(Count, 32 + 1 + 35);

	let Written = Dir.path().join("schema.json");

	assert!(Written.is_file());

	let Value =
		WaterSchema::JSON::Read(&Written).expect("schema.json is valid JSON");

	let Interfaces = Value
		.get("interfaces")
		.and_then(|Each| Each.as_array())
		.expect("interfaces array");

	assert_eq!(Interfaces.len(), 1);

	assert_eq!(Interfaces[0]["name"], "ILanguageFeaturesService");

	let Fields = Interfaces[0]
		.get("fields")
		.and_then(|Each| Each.as_array())
		.expect("fields array");

	assert_eq!(Fields.len(), 32);

	assert_eq!(Fields[0]["name"], "referenceProvider");

	assert_eq!(Fields[0]["type"], "LanguageFeatureRegistry<ReferenceProvider>");

	assert_eq!(Fields[0]["readonly"], true);

	let Methods = Value
		.get("methods")
		.and_then(|Each| Each.as_array())
		.expect("methods array");

	assert_eq!(Methods.len(), 35);

	assert_eq!(Methods[0]["name"], "registerCodeActionsProvider");

	assert_eq!(Methods[0]["namespace"], "languages");

	assert_eq!(Methods[0]["targets"][0], "registerCodeActionProvider");

	let InterfaceMethods = Interfaces[0]
		.get("methods")
		.and_then(|Each| Each.as_array())
		.expect("interface methods array");

	assert_eq!(InterfaceMethods.len(), 1);

	assert_eq!(InterfaceMethods[0]["name"], "setNotebookTypeResolver");

	let Api = Value
		.get("api")
		.and_then(|Each| Each.as_array())
		.expect("api array");

	assert_eq!(Api.len(), 156);

	for Entry in Api {
		assert!(Entry.get("namespace").and_then(|Each| Each.as_str()).is_some());
		assert!(Entry.get("name").and_then(|Each| Each.as_str()).is_some());
		assert!(Entry.get("params").and_then(|Each| Each.as_array()).is_some());
		assert!(Entry.get("returns").and_then(|Each| Each.as_str()).is_some());
	}

	let Execute = Api
		.iter()
		.find(|Each| {
			Each["namespace"] == "commands" && Each["name"] == "executeCommand"
		})
		.expect("commands.executeCommand api entry");

	assert_eq!(Execute["returns"], "Thenable<T>");

	assert_eq!(Execute["params"][0]["name"], "command");
	assert_eq!(Execute["params"][0]["type"], "string");
	assert_eq!(Execute["params"][0]["optional"], false);

	assert_eq!(Execute["params"][1]["name"], "rest");
	assert_eq!(Execute["params"][1]["type"], "any[]");
	assert_eq!(Execute["params"][1]["optional"], true);
}

#[test]
fn Missing_Interface_Refused() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Empty = Dir.path().join("empty.ts");

	std::fs::write(&Empty, "export interface Other {}\n")
		.expect("write empty fixture");

	let Error = Schema::Parse::Fn(&Empty, &Real_ExtHost())
		.expect_err("missing ILanguageFeaturesService refused");

	assert!(Error.contains("ILanguageFeaturesService"), "{Error}");
}

#[test]
fn Missing_Languages_Refused() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Empty = Dir.path().join("empty.ts");

	std::fs::write(&Empty, "const other = {};\n").expect("write empty fixture");

	let Error = Schema::Parse::Fn(&Real_Features(), &Empty)
		.expect_err("missing languages object refused");

	assert!(Error.contains("languages"), "{Error}");
}
