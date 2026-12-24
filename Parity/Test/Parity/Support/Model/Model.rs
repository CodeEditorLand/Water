//! # Parity::Test::Parity::Support::Model::Model: Model

//! ## Contract
//!
//! - Leaf `Support::Model::Model` of `Parity::Test::Parity`; the parent router contract applies.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use ::Parity::Parity;

use Hosted::JSON;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Builds the fixture schema model with interface fields, one interface method
/// and one namespace method.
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

		Methods:vec![Method {
			Name:"registerHoverProvider".into(),

			Namespace:"languages".into(),

			Params:vec![
				Method_Param {
					Name:"selector".into(),

					Type:"DocumentSelector".into(),

					Optional:false,

					Rest:false,
				},
				Method_Param {
					Name:"provider".into(),

					Type:"HoverProvider".into(),

					Optional:false,

					Rest:false,
				},
			],

			Return:"Disposable".into(),

			Signature:"registerHoverProvider(selector: DocumentSelector, \
			           provider: HoverProvider): Disposable"
				.into(),

			Target:vec!["registerHoverProvider".into()],
		}],

		API:Vec::new(),

		Types:Default::default(),
	}
}
