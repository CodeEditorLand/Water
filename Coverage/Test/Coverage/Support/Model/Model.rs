//! # Coverage::Test::Coverage::Support::Model::Model: Model

//! ## Contract
//!
//! - Leaf `Support::Model::Model` of `Coverage::Test::Coverage`; the parent
//!   router contract applies.

/// Builds the fixture schema model used by coverage tests.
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

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::json;

use tempfile::TempDir;

use Coverage::Coverage;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
