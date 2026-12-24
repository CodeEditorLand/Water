//! # Reverse::Test::Reverse::Support::Fixture::Model: Model

//! ## Contract
//!
//! - Leaf `Support::Fixture::Model` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Builds the fixture schema model used by every test.
pub fn Fn() -> Model {
	Model {
		Interfaces:vec![Interface {
			Name:"ILanguageFeaturesService".into(),

			Fields:vec![
				Field {
					Name:"hoverProvider".into(),
					Type:"LanguageFeatureRegistry<HoverProvider>".into(),
					Readonly:true,
				},
				Field {
					Name:"completionProvider".into(),
					Type:"LanguageFeatureRegistry<CompletionItemProvider>"
						.into(),
					Readonly:true,
				},
			],

			Methods:vec![Method {
				Name:"setNotebookTypeResolver".into(),

				Namespace:"ILanguageFeaturesService".into(),

				Params:vec![Method_Param {
					Name:"resolver".into(),

					Type:"NotebookInfoResolver | undefined".into(),

					Optional:false,

					Rest:false,
				}],

				Return:"void".into(),

				Signature:"setNotebookTypeResolver(resolver: \
				           NotebookInfoResolver | undefined): void"
					.into(),

				Target:Vec::new(),
			}],
		}],

		Methods:vec![
			Method {
				Name:"registerHoverProvider".into(),

				Namespace:"languages".into(),

				Params:vec![
					Method_Param {
						Name:"selector".into(),

						Type:"vscode.DocumentSelector".into(),

						Optional:false,

						Rest:false,
					},
					Method_Param {
						Name:"provider".into(),

						Type:"vscode.HoverProvider".into(),

						Optional:false,

						Rest:false,
					},
				],

				Return:"vscode.Disposable".into(),

				Signature:"registerHoverProvider(selector: \
				           vscode.DocumentSelector, provider: \
				           vscode.HoverProvider): vscode.Disposable"
					.into(),

				Target:vec!["registerHoverProvider".into()],
			},
			Method {
				Name:"registerDefinitionProvider".into(),

				Namespace:"languages".into(),

				Params:vec![
					Method_Param {
						Name:"selector".into(),

						Type:"vscode.DocumentSelector".into(),

						Optional:false,

						Rest:false,
					},
					Method_Param {
						Name:"provider".into(),

						Type:"vscode.DefinitionProvider".into(),

						Optional:false,

						Rest:false,
					},
				],

				Return:"vscode.Disposable".into(),

				Signature:"registerDefinitionProvider(selector: \
				           vscode.DocumentSelector, provider: \
				           vscode.DefinitionProvider): vscode.Disposable"
					.into(),

				Target:vec!["registerDefinitionProvider".into()],
			},
		],

		API:Vec::new(),

		Types:Default::default(),
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::{Code, JSON};

use ::Reverse::{
	Identity::{
		Aliases,
		Callable,
		Declared,
		Gate,
		Normalize,
		Preferred,
		Status,
		Symbols,
		Union,
	},
	Reverse,
};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
