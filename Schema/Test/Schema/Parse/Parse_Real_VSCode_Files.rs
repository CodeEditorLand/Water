//! # Schema::Test::Schema::Parse::Parse_Real_VSCode_Files: Parse_Real_VSCode_Files
//!
//! ## Contract
//!
//! - Leaf `Parse::Parse_Real_VSCode_Files` of `Schema::Test::Schema`; the
//!   parent router contract applies.

/// Asserts the real files yield 32 fields, one interface method and 35
/// distinct methods with exact targets.
#[test]
fn Fn() {

	let Model = Schema::Parse::Fn(
		&crate::Support::Real_Features::Fn(),

		&crate::Support::Real_ExtHost::Fn(),
	)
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

	assert_eq!(Interface.Methods[0].Return, "void");

	assert_eq!(
		Interface.Methods[0].Params,

		vec![Schema::Shape::Method_Param::Struct {
			Name:"resolver".to_string(),

			Type:"NotebookInfoResolver | undefined".to_string(),

			Optional:false,

			Rest:false,
		}]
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

	let Completion = Model
		.Methods
		.iter()
		.find(|Method| Method.Name == "registerCompletionItemProvider")
		.expect("registerCompletionItemProvider method");

	assert_eq!(Completion.Params.len(), 3);

	assert_eq!(Completion.Params[0].Name, "selector");

	assert_eq!(Completion.Params[0].Type, "vscode.DocumentSelector");

	assert!(!Completion.Params[0].Optional);

	assert_eq!(Completion.Params[2].Name, "triggerCharacters");

	assert_eq!(Completion.Params[2].Type, "string[]");

	assert!(Completion.Params[2].Optional);

	assert!(Completion.Params[2].Rest);

	assert_eq!(Completion.Return, "vscode.Disposable");

	assert!(Completion.Signature.starts_with(
		"registerCompletionItemProvider(selector: vscode.DocumentSelector"
	));

	// The singular/plural pairs stay distinct: the public `languages` method
	// and the `extHostLanguageFeatures` target are both recorded verbatim.
	assert!(!MethodNames.contains(&"registerCodeActionProvider"));

	assert!(!MethodNames.contains(&"registerInlineCompletionsProvider"));

	assert!(!MethodNames.contains(&"registerDocumentOnDropEditProvider"));

	assert_eq!(
		Model
			.Methods
			.iter()
			.find(|Method| Method.Name == "registerCodeActionsProvider")
			.expect("registerCodeActionsProvider method")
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
			.expect("registerInlineCompletionItemProvider method")
			.Target,

		vec!["registerInlineCompletionsProvider".to_string()]
	);

	assert_eq!(
		Model
			.Methods
			.iter()
			.find(|Method| Method.Name == "registerDocumentDropEditProvider")
			.expect("registerDocumentDropEditProvider method")
			.Target,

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

use std::path::{Path, PathBuf};

use Schema::Schema;
