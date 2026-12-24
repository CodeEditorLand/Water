//! # Schema::Test::Fixture::Fixture::Golden_Output_Deterministic: Golden_Output_Deterministic
//!
//! ## Contract
//!
//! - Leaf `Fixture::Golden_Output_Deterministic` of `Schema::Test::Fixture`; the parent router contract applies.

use std::path::{Path, PathBuf};

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Asserts repeated generation is byte-identical and matches the minimal
/// golden texts.
#[test]
fn Fn() {
	let Model = crate::Support::Real_Model::Fn();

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

	let Texts = Fixture::Text::Texts::Fn(&Model).expect("fixture texts");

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
		crate::Support::NOTEBOOK_SIGNATURE::Const,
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
		crate::Support::CODE_ACTIONS_SIGNATURE::Const,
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

				Signature:crate::Support::NOTEBOOK_SIGNATURE::Const.to_string(),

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

			Signature:crate::Support::HOVER_SIGNATURE::Const.to_string(),

			Target:vec!["registerHoverProvider".to_string()],
		}],

		API:Vec::new(),

		Types:Default::default(),
	};

	assert!(
		crate::Support::Same_Program::Fn(
		&Fixture::Feature::Language_Features::Fn(&Minimal)
			.expect("minimal features"),
			crate::Support::MINIMAL_FEATURES::Const
		),
		"minimal features fixture AST drifted"
	);

	assert_eq!(
		Fixture::Feature::Ext_Host::Fn(&Minimal).expect("minimal extHost"),
		crate::Support::MINIMAL_EXTHOST::Const
	);
}
