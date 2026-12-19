//! # Schema::Test::Schema: parser contract
//!
//! ## Contract
//!
//! - Tests the AST parser against both the vendored VS Code files and small
//!   fixtures: exact interface fields, exact `languages.register*Provider`
//!   method names, near-duplicates kept distinct, the written `schema.json`,
//!   `vscode.d.ts` API functions and `API_Params`.
//! - `MUST` fail when a count, name or shape does not match VS Code
//!   (mechanism: `assert_eq!`/`assert!` panics).
//!
//! ## Limits
//!
//! - Reads the vendored Editor sources and `Test/Fixtures`; those files must
//!   exist for the suite to run.
//! - Pins exact counts (32 fields, 35 methods, 156 API entries, 123 API keys);
//!   a vendored Editor update requires updating them.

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

use ::Schema::Schema;

/// Returns the repository root three levels above the crate manifest.
fn Repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }

/// Path to the vendored VS Code `languageFeatures.ts`.
fn Real_Features() -> PathBuf {
	Repo().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/\
		 languageFeatures.ts",
	)
}

/// Path to the vendored VS Code `extHost.api.impl.ts`.
fn Real_ExtHost() -> PathBuf {
	Repo().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/\
		 extHost.api.impl.ts",
	)
}

/// Path to the vendored VS Code `vscode.d.ts`.
fn Real_Dts() -> PathBuf {
	Repo().join(
		"Dependency/Microsoft/Dependency/Editor/src/vscode-dts/vscode.d.ts",
	)
}

/// Path to a fixture file under `Test/Fixtures`.
fn Fixture(Name:&str) -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("Test/Fixtures").join(Name)
}

/// Asserts the real files yield 32 fields, one interface method and 35
/// distinct methods with exact targets.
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
		CodeActions.Target,
		vec!["registerCodeActionProvider".to_string()]
	);

	let InlineCompletions = Model
		.Methods
		.iter()
		.find(|Method| Method.Name == "registerInlineCompletionItemProvider")
		.expect("registerInlineCompletionItemProvider method");

	assert_eq!(
		InlineCompletions.Target,
		vec!["registerInlineCompletionsProvider".to_string()]
	);

	let DocumentDrop = Model
		.Methods
		.iter()
		.find(|Method| Method.Name == "registerDocumentDropEditProvider")
		.expect("registerDocumentDropEditProvider method");

	assert_eq!(
		DocumentDrop.Target,
		vec!["registerDocumentOnDropEditProvider".to_string()]
	);

	assert!(Model.Methods.iter().all(|Method| {
		Method.Namespace == "languages"
			&& Method.Name.starts_with("register")
			&& Method.Name.ends_with("Provider")
			&& Method.Signature.starts_with(&format!("{}(", Method.Name))
			&& !Method.Target.is_empty()
	}));

	// No duplicate method names.
	let mut Unique = MethodNames.clone();

	Unique.sort_unstable();

	Unique.dedup();

	assert_eq!(Unique.len(), MethodNames.len());
}

/// Asserts fixture near-duplicates keep exact names and targets distinct.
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

/// Asserts `schema.json` carries the expected interfaces, methods and API
/// entries.
#[test]
fn Write_Schema_Json() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Count = Schema::Fn(&Real_Features(), &Real_ExtHost(), Dir.path())
		.expect("schema.json written");

	assert_eq!(Count, 32 + 1 + 35);

	let Written = Dir.path().join("schema.json");

	assert!(Written.is_file());

	let Value =
		::Schema::JSON::Read(&Written).expect("schema.json is valid JSON");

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

	let API =
		Value.get("api").and_then(|Each| Each.as_array()).expect("api array");

	assert_eq!(API.len(), 156);

	for Entry in API {
		assert!(
			Entry.get("namespace").and_then(|Each| Each.as_str()).is_some()
		);

		assert!(Entry.get("name").and_then(|Each| Each.as_str()).is_some());

		assert!(Entry.get("params").and_then(|Each| Each.as_array()).is_some());

		assert!(Entry.get("returns").and_then(|Each| Each.as_str()).is_some());
	}

	let Execute = API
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

/// Asserts a file without `ILanguageFeaturesService` is refused naming the
/// interface.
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

/// Asserts a file without the `languages` object is refused naming it.
#[test]
fn Missing_Languages_Refused() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Empty = Dir.path().join("empty.ts");

	std::fs::write(&Empty, "const other = {};\n").expect("write empty fixture");

	let Error = Schema::Parse::Fn(&Real_Features(), &Empty)
		.expect_err("missing languages object refused");

	assert!(Error.contains("languages"), "{Error}");
}

/// Asserts the real `vscode.d.ts` yields 156 sorted API entries across 16
/// namespaces.
#[test]
fn Parse_Vscode_Dts_API() {
	let API = Schema::Parse::API(&Real_Dts()).expect("vscode.d.ts parses");

	assert_eq!(API.len(), 156);

	for Pair in API.windows(2) {
		let Left = (&Pair[0].Namespace, &Pair[0].Name);

		let Right = (&Pair[1].Namespace, &Pair[1].Name);

		assert!(Left <= Right, "api entries not sorted: {Left:?} > {Right:?}");
	}

	let Namespaces:Vec<&str> =
		API.iter().map(|Entry| Entry.Namespace.as_str()).collect();

	let mut Unique = Namespaces.clone();

	Unique.sort_unstable();

	Unique.dedup();

	assert_eq!(Unique.len(), 16);

	for Expected in [
		"authentication",
		"chat",
		"commands",
		"comments",
		"debug",
		"env",
		"extensions",
		"l10n",
		"languages",
		"lm",
		"notebooks",
		"scm",
		"tasks",
		"tests",
		"window",
		"workspace",
	] {
		assert!(Unique.contains(&Expected), "missing namespace {Expected}");
	}

	let Execute = API
		.iter()
		.find(|Entry| {
			Entry.Namespace == "commands" && Entry.Name == "executeCommand"
		})
		.expect("commands.executeCommand");

	assert_eq!(Execute.Returns, "Thenable<T>");

	assert_eq!(
		Execute.Params,
		vec![
			Schema::API_Param {
				Name:"command".to_string(),
				Type:"string".to_string(),
				Optional:false,
			},
			Schema::API_Param {
				Name:"rest".to_string(),
				Type:"any[]".to_string(),
				Optional:true,
			},
		]
	);

	let Open = API
		.iter()
		.find(|Entry| {
			Entry.Namespace == "workspace" && Entry.Name == "openTextDocument"
		})
		.expect("workspace.openTextDocument");

	assert_eq!(Open.Returns, "Thenable<TextDocument>");

	assert_eq!(Open.Params.len(), 2);

	assert_eq!(Open.Params[0].Name, "uri");

	assert_eq!(Open.Params[0].Type, "Uri");

	assert!(!Open.Params[0].Optional);

	assert_eq!(Open.Params[1].Name, "options");

	assert!(Open.Params[1].Optional);

	let Info = API
		.iter()
		.find(|Entry| {
			Entry.Namespace == "window"
				&& Entry.Name == "showInformationMessage"
		})
		.expect("window.showInformationMessage");

	assert_eq!(Info.Returns, "Thenable<T | undefined>");

	assert_eq!(Info.Params.len(), 2);

	assert_eq!(Info.Params[0].Name, "message");

	assert_eq!(Info.Params[0].Type, "string");

	assert!(!Info.Params[0].Optional);

	assert_eq!(Info.Params[1].Name, "items");

	assert_eq!(Info.Params[1].Type, "T[]");

	assert!(Info.Params[1].Optional);

	let Comment = API
		.iter()
		.find(|Entry| {
			Entry.Namespace == "comments"
				&& Entry.Name == "createCommentController"
		})
		.expect("comments.createCommentController");

	assert_eq!(Comment.Returns, "CommentController");

	assert_eq!(Comment.Params.len(), 2);

	assert_eq!(Comment.Params[0].Name, "id");

	assert_eq!(Comment.Params[0].Type, "string");

	assert_eq!(Comment.Params[1].Name, "label");

	assert_eq!(Comment.Params[1].Type, "string");

	let Param_Count:usize = API.iter().map(|Entry| Entry.Params.len()).sum();

	assert!(Param_Count > API.len());

	assert!(API.iter().all(|Entry| !Entry.Returns.is_empty()));

	assert!(API.iter().all(|Entry| {
		Entry
			.Params
			.iter()
			.all(|Param| !Param.Name.is_empty() && !Param.Type.is_empty())
	}));
}

/// Asserts the fixture `vscode.d.ts` preserves overloads, params and
/// optionality.
#[test]
fn Parse_Vscode_Dts_Fixture() {
	let API = Schema::Parse::API(&Fixture("vscode.d.ts"))
		.expect("fixture vscode.d.ts parses");

	let Keys:Vec<(&str, &str)> = API
		.iter()
		.map(|Entry| (Entry.Namespace.as_str(), Entry.Name.as_str()))
		.collect();

	assert_eq!(
		Keys,
		vec![
			("commands", "executeCommand"),
			("comments", "createCommentController"),
			("window", "showInformationMessage"),
			("window", "showInformationMessage"),
			("window", "showTextDocument"),
			("workspace", "openTextDocument"),
		]
	);

	let Execute = &API[0];

	assert_eq!(Execute.Returns, "Thenable<T>");

	assert_eq!(Execute.Params.len(), 2);

	assert_eq!(Execute.Params[0].Name, "command");

	assert_eq!(Execute.Params[0].Type, "string");

	assert!(!Execute.Params[0].Optional);

	assert_eq!(Execute.Params[1].Name, "rest");

	assert_eq!(Execute.Params[1].Type, "any[]");

	assert!(Execute.Params[1].Optional);

	let First_Info = &API[2];

	assert_eq!(First_Info.Returns, "Thenable<T | undefined>");

	assert_eq!(First_Info.Params.len(), 2);

	assert_eq!(First_Info.Params[1].Name, "items");

	let Second_Info = &API[3];

	assert_eq!(Second_Info.Params.len(), 3);

	assert_eq!(Second_Info.Params[1].Name, "options");

	assert_eq!(Second_Info.Params[1].Type, "MessageOptions");

	assert!(!Second_Info.Params[1].Optional);

	assert_eq!(Second_Info.Params[2].Name, "items");

	assert!(Second_Info.Params[2].Optional);

	let Show = &API[4];

	assert_eq!(Show.Returns, "Thenable<TextEditor>");

	assert_eq!(Show.Params.len(), 2);

	assert_eq!(Show.Params[0].Name, "document");

	assert_eq!(Show.Params[0].Type, "TextDocument");

	assert_eq!(Show.Params[1].Name, "column");

	assert_eq!(Show.Params[1].Type, "ViewColumn");

	assert!(Show.Params[1].Optional);

	let Comment = &API[1];

	assert_eq!(Comment.Returns, "CommentController");

	assert_eq!(Comment.Params.len(), 2);

	assert_eq!(Comment.Params[0].Name, "id");

	assert_eq!(Comment.Params[1].Name, "label");
}

/// Asserts `API_Params` maps 123 keys and keeps the first overload's
/// parameters.
#[test]
fn API_Params_Map() {
	let Model = Schema::Parse::Fn_With_API(
		&Real_Features(),
		&Real_ExtHost(),
		&Real_Dts(),
	)
	.expect("schema with api parses");

	assert_eq!(Model.Interfaces.len(), 1);

	assert_eq!(Model.Interfaces[0].Fields.len(), 32);

	assert_eq!(Model.Interfaces[0].Methods.len(), 1);

	assert_eq!(Model.Methods.len(), 35);

	assert_eq!(Model.API.len(), 156);

	let Map = Schema::API_Params(&Model);

	assert_eq!(Map.len(), 123);

	let Execute = Map.get("commands.executeCommand").expect("executeCommand");

	assert_eq!(Execute.len(), 2);

	assert_eq!(Execute[0].Name, "command");

	assert_eq!(Execute[0].Type, "string");

	assert!(!Execute[0].Optional);

	assert_eq!(Execute[1].Name, "rest");

	assert_eq!(Execute[1].Type, "any[]");

	assert!(Execute[1].Optional);

	let Info = Map
		.get("window.showInformationMessage")
		.expect("showInformationMessage");

	assert_eq!(Info.len(), 2);

	assert_eq!(Info[0].Name, "message");

	assert!(!Map.contains_key("other.method"));
}

/// Asserts a missing file and a non-vscode module block are refused.
#[test]
fn Missing_Vscode_Dts_Refused() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Missing = Dir.path().join("missing.d.ts");

	let Error =
		Schema::Parse::Fn_With_API(&Real_Features(), &Real_ExtHost(), &Missing)
			.expect_err("missing vscode.d.ts refused");

	assert!(Error.contains("missing.d.ts"), "{Error}");

	let Other = Dir.path().join("other.d.ts");

	std::fs::write(&Other, "declare module 'other' {}\n")
		.expect("write other module fixture");

	let Error =
		Schema::Parse::API(&Other).expect_err("missing vscode module refused");

	assert!(Error.contains("vscode"), "{Error}");
}
