//! # Schema::Test::Fixture: procedural fixture contract
//!
//! ## Contract
//!
//! - Tests the procedural TypeScript fixture generator: round-trip of the real
//!   parsed schema (`Schema -> Fixture -> Schema`), deterministic golden
//!   output, filtered variants dropping a field, and refusal of malformed
//!   models.
//! - `MUST` fail when an identifier, signature, field or target is lost or
//!   altered after regeneration (mechanism: `assert_eq!`/`assert!` panics).
//!
//! ## Limits
//!
//! - Reads the vendored Editor `languageFeatures.ts` and `extHost.api.impl.ts`
//!   from the repository; those files must exist for the real-model tests.
//! - Compares minimal fixtures against inline expected strings; a formatting
//!   change in the OXC codegen output requires updating them.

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

use ::Schema::{
	Fixture,
	Schema::{self, Field, Interface, Method, Method_Param, Model},
};

/// Exact `setNotebookTypeResolver` signature expected in the fixture.
const NOTEBOOK_SIGNATURE:&str = concat!(
	"setNotebookTypeResolver(resolver: ",
	"NotebookInfoResolver | undefined): void"
);

/// Exact `registerHoverProvider` signature expected in the minimal fixture.
const HOVER_SIGNATURE:&str = concat!(
	"registerHoverProvider(selector: vscode.DocumentSelector, ",
	"provider: vscode.HoverProvider): vscode.Disposable"
);

/// Exact `registerCodeActionsProvider` signature expected in the fixture.
const CODE_ACTIONS_SIGNATURE:&str = concat!(
	"registerCodeActionsProvider(selector: vscode.DocumentSelector, ",
	"provider: vscode.CodeActionProvider, ",
	"metadata?: vscode.CodeActionProviderMetadata): vscode.Disposable"
);

/// Expected `languageFeatures.ts` text for the minimal model.
const MINIMAL_FEATURES:&str = include_str!("Assets/MinimalFeatures.ts");

/// Expected `extHost.api.impl.ts` text for the minimal model.
const MINIMAL_EXTHOST:&str = concat!(
	"declare const vscode: any;\n",
	"declare const extHostLanguageFeatures: any;\n",
	"declare const extension: any;\n",
	"declare function checkSelector(selector: any): any;\n",
	"const languages: typeof vscode.languages = { registerHoverProvider(selector: \
	 vscode.DocumentSelector, provider: \
	 vscode.HoverProvider): vscode.Disposable {\n",
	"\treturn extHostLanguageFeatures.registerHoverProvider();\n",
	"} };\n",
);

/// Returns the repository root three levels above the crate manifest.
fn Repo() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }

/// Path to the vendored VS Code `languageFeatures.ts`.
fn Real_Features() -> PathBuf {
	Repo().join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/",
		"common/services/languageFeatures.ts"
	))
}

/// Path to the vendored VS Code `extHost.api.impl.ts`.
fn Real_ExtHost() -> PathBuf {
	Repo().join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/",
		"api/common/extHost.api.impl.ts"
	))
}

/// Parses the vendored VS Code files into the real schema model.
fn Real_Model() -> Model {
	Schema::Parse::Fn(&Real_Features(), &Real_ExtHost())
		.expect("real schema parses")
}

/// Compares two TS sources by parsing both with the same OXC compiler the
/// schema uses and normalizing through `oxc_codegen` (comments and
/// whitespace irrelevant, no hand-rolled stripping).
fn Same_Program(Left:&str, Right:&str) -> bool {
	fn Normalize(Text:&str) -> String {
		let Allocator = oxc_allocator::Allocator::default();

		let Parsed = oxc_parser::Parser::new(
			&Allocator,
			Text,
			Rest::Classify::SourceType::Fn("fixture.ts"),
		)
		.parse();

		oxc_codegen::Codegen::new()
			.with_options(oxc_codegen::CodegenOptions::minify())
			.build(&Parsed.program)
			.code
	}

	Normalize(Left) == Normalize(Right)
}

#[test]
fn Round_Trip_Real_Model() {
	let Model = Real_Model();

	let Dir = tempfile::tempdir().expect("temp dir");

	assert_eq!(
		Fixture::Fn(&Model, Dir.path()).expect("fixture generated"),
		32 + 1 + 35
	);

	let Features = Dir.path().join("languageFeatures.ts");

	let ExtHost = Dir.path().join("extHost.api.impl.ts");

	assert!(Features.is_file(), "languageFeatures.ts missing");
	assert!(ExtHost.is_file(), "extHost.api.impl.ts missing");

	let Reparsed = Schema::Parse::Fn(&Features, &ExtHost)
		.expect("generated fixture parses");

	assert_eq!(Reparsed, Model);

	assert_eq!(Reparsed.Interfaces.len(), 1);

	let Interface = &Reparsed.Interfaces[0];

	assert_eq!(Interface.Name, "ILanguageFeaturesService");
	assert_eq!(Interface.Fields, Model.Interfaces[0].Fields);
	assert_eq!(Interface.Fields.len(), 32);
	assert_eq!(Interface.Methods, Model.Interfaces[0].Methods);
	assert_eq!(Interface.Methods.len(), 1);
	assert_eq!(Interface.Methods[0].Name, "setNotebookTypeResolver");
	assert_eq!(Interface.Methods[0].Signature, NOTEBOOK_SIGNATURE);

	let Hover = Interface
		.Fields
		.iter()
		.find(|Field| Field.Name == "hoverProvider")
		.expect("hoverProvider field");

	assert_eq!(Hover.Type, "LanguageFeatureRegistry<HoverProvider>");
	assert!(Hover.Readonly);

	assert_eq!(Reparsed.Methods.len(), 35);
	assert_eq!(Reparsed.Methods, Model.Methods);

	for Expected in [
		"registerCodeActionsProvider",
		"registerInlineCompletionItemProvider",
		"registerDocumentDropEditProvider",
	] {
		assert!(
			Reparsed.Methods.iter().any(|Method| Method.Name == Expected),
			"missing method {Expected}"
		);
	}

	let CodeActions = Reparsed
		.Methods
		.iter()
		.find(|Method| Method.Name == "registerCodeActionsProvider")
		.expect("registerCodeActionsProvider method");

	assert_eq!(CodeActions.Namespace, "languages");

	assert_eq!(
		CodeActions.Target,
		vec!["registerCodeActionProvider".to_string()]
	);

	assert_eq!(
		Reparsed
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
		Reparsed
			.Methods
			.iter()
			.find(|Method| Method.Name == "registerDocumentDropEditProvider")
			.expect("registerDocumentDropEditProvider method")
			.Target,
		vec!["registerDocumentOnDropEditProvider".to_string()]
	);
}

/// Asserts repeated generation is byte-identical and matches the minimal
/// golden texts.
#[test]
fn Golden_Output_Deterministic() {
	let Model = Real_Model();

	let First = tempfile::tempdir().expect("temp dir");

	let Second = tempfile::tempdir().expect("temp dir");

	Fixture::Fn(&Model, First.path()).expect("first fixture generated");

	Fixture::Fn(&Model, Second.path()).expect("second fixture generated");

	for Name in ["languageFeatures.ts", "extHost.api.impl.ts"] {
		let A =
			std::fs::read(First.path().join(Name)).expect("first fixture file");

		assert_eq!(
			A,
			std::fs::read(Second.path().join(Name))
				.expect("second fixture file"),
			"fixture output drifted for {Name}"
		);

		assert!(
			!String::from_utf8_lossy(&A).contains("@ts-nocheck"),
			"generated fixture must not need @ts-nocheck: {Name}"
		);
	}

	let Texts = Fixture::Texts(&Model).expect("fixture texts");

	assert_eq!(Texts.len(), 2);

	assert_eq!(Texts[0].0, "languageFeatures.ts");

	assert_eq!(Texts[1].0, "extHost.api.impl.ts");

	assert_eq!(
		std::fs::read_to_string(First.path().join("languageFeatures.ts"))
			.expect("features text"),
		Texts[0].1
	);

	assert_eq!(
		std::fs::read_to_string(First.path().join("extHost.api.impl.ts"))
			.expect("extHost text"),
		Texts[1].1
	);

	let Features = &Texts[0].1;

	let ExtHost = &Texts[1].1;

	for Needle in [
		"type LanguageFeatureRegistry<T> = unknown;",
		"type HoverProvider = unknown;",
		"type CompletionItemProvider = unknown;",
		"interface ILanguageFeaturesService {",
		"readonly hoverProvider: LanguageFeatureRegistry<HoverProvider>;",
		NOTEBOOK_SIGNATURE,
	] {
		assert!(
			Features.contains(Needle),
			"languageFeatures.ts missing {Needle}"
		);
	}

	for Needle in [
		"declare const vscode: any;",
		"declare const extHostLanguageFeatures: any;",
		"declare const extension: any;",
		"declare function checkSelector(",
		"const languages: typeof vscode.languages = {",
		CODE_ACTIONS_SIGNATURE,
		"return extHostLanguageFeatures.registerCodeActionProvider();",
		"return extHostLanguageFeatures.registerInlineCompletionsProvider();",
		"return extHostLanguageFeatures.registerDocumentOnDropEditProvider();",
	] {
		assert!(
			ExtHost.contains(Needle),
			"extHost.api.impl.ts missing {Needle}"
		);
	}

	let Minimal = Model {
		Interfaces:vec![Interface {
			Name:"ILanguageFeaturesService".to_string(),

			Fields:vec![Field {
				Name:"hoverProvider".to_string(),

				Type:"LanguageFeatureRegistry<HoverProvider>".to_string(),

				Readonly:true,
			}],

			Methods:vec![Method {
				Name:"setNotebookTypeResolver".to_string(),

				Namespace:"ILanguageFeaturesService".to_string(),

				Params:vec![Method_Param {
					Name:"resolver".to_string(),

					Type:"NotebookInfoResolver | undefined".to_string(),

					Optional:false,

					Rest:false,
				}],

				Return:"void".to_string(),

				Signature:NOTEBOOK_SIGNATURE.to_string(),

				Target:Vec::new(),
			}],
		}],

		Methods:vec![Method {
			Name:"registerHoverProvider".to_string(),

			Namespace:"languages".to_string(),

			Params:vec![
				Method_Param {
					Name:"selector".to_string(),

					Type:"vscode.DocumentSelector".to_string(),

					Optional:false,

					Rest:false,
				},
				Method_Param {
					Name:"provider".to_string(),

					Type:"vscode.HoverProvider".to_string(),

					Optional:false,

					Rest:false,
				},
			],

			Return:"vscode.Disposable".to_string(),

			Signature:HOVER_SIGNATURE.to_string(),

			Target:vec!["registerHoverProvider".to_string()],
		}],

		API:Vec::new(),

		Types:Default::default(),
	};

	assert!(
		Same_Program(
			&Fixture::Language_Features(&Minimal).expect("minimal features"),
			MINIMAL_FEATURES
		),
		"minimal features fixture AST drifted"
	);

	assert_eq!(
		Fixture::Ext_Host(&Minimal).expect("minimal extHost"),
		MINIMAL_EXTHOST
	);
}

/// Asserts dropping `hoverProvider` removes the field and its provider alias
/// end to end.
#[test]
fn Filtered_Variant_Drops_Field() {
	let Model = Real_Model();

	let Filtered = Fixture::Without_Field(&Model, "hoverProvider");

	assert_eq!(Filtered.Interfaces[0].Fields.len(), 31);

	assert!(
		Filtered.Interfaces[0]
			.Fields
			.iter()
			.all(|Field| Field.Name != "hoverProvider")
	);

	let Dir = tempfile::tempdir().expect("temp dir");

	assert_eq!(
		Fixture::Fn(&Filtered, Dir.path()).expect("filtered fixture generated"),
		31 + 1 + 35
	);

	let Features = Dir.path().join("languageFeatures.ts");

	let ExtHost = Dir.path().join("extHost.api.impl.ts");

	let Features_Text =
		std::fs::read_to_string(&Features).expect("features text");

	assert!(!Features_Text.contains("hoverProvider"), "removed field emitted");

	assert!(
		!Features_Text.contains("HoverProvider"),
		"removed provider alias emitted"
	);

	assert!(Features_Text.contains(concat!(
		"readonly completionProvider: ",
		"LanguageFeatureRegistry<CompletionItemProvider>;"
	)));

	let Reparsed = Schema::Parse::Fn(&Features, &ExtHost)
		.expect("filtered fixture parses");

	assert_eq!(Reparsed.Interfaces.len(), 1);

	assert_eq!(Reparsed.Interfaces[0].Name, "ILanguageFeaturesService");

	assert_eq!(Reparsed.Interfaces[0].Fields.len(), 31);

	assert!(
		Reparsed.Interfaces[0]
			.Fields
			.iter()
			.find(|Field| Field.Name == "hoverProvider")
			.is_none(),
		"removed field must not survive the round trip"
	);

	let Expected:Vec<Field> = Model.Interfaces[0]
		.Fields
		.iter()
		.filter(|Field| Field.Name != "hoverProvider")
		.cloned()
		.collect();

	assert_eq!(Reparsed.Interfaces[0].Fields, Expected);

	assert_eq!(Reparsed.Interfaces[0].Methods, Model.Interfaces[0].Methods);

	assert_eq!(Reparsed.Methods, Model.Methods);
}

/// Asserts non-registry field types and empty interface lists are refused
/// with the field or interface named.
#[test]
fn Refuses_Malformed_Model() {
	let mut Model = Real_Model();

	Model.Interfaces[0].Fields[0].Type = "unknown".to_string();

	let Field_Name = Model.Interfaces[0].Fields[0].Name.clone();

	let Error = Fixture::Language_Features(&Model)
		.expect_err("non-registry field must be refused");

	assert!(Error.contains(&Field_Name), "{Error}");

	assert!(Error.contains("LanguageFeatureRegistry"), "{Error}");

	let Empty = Model {
		Interfaces:Vec::new(),

		Methods:Model.Methods.clone(),

		API:Vec::new(),

		Types:Default::default(),
	};

	let Error = Fixture::Language_Features(&Empty)
		.expect_err("model without interface refused");

	assert!(Error.contains("interface"), "{Error}");
}
