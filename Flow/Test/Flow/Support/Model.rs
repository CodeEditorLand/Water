//! # Flow::Test::Flow::Support::Model: Model

//! ## Contract
//!
//! - Leaf `Support::Model` of `Flow::Test::Flow`; the parent router contract
//!   applies.

/// The fixture schema model: the 14 fields used by the fixture ProviderType
/// plus the matching `register*Provider` methods.
pub fn Fn() -> Model {

	Model {
		Interfaces:vec![Interface {
			Name:"ILanguageFeaturesService".into(),

			Fields:vec![
				crate::Support::Field_Fn::Fn(
					"completionProvider",

					"CompletionItemProvider",
				),

				crate::Support::Field_Fn::Fn("hoverProvider", "HoverProvider"),

				crate::Support::Field_Fn::Fn(
					"definitionProvider",

					"DefinitionProvider",
				),

				crate::Support::Field_Fn::Fn(
					"typeDefinitionProvider",

					"TypeDefinitionProvider",
				),

				crate::Support::Field_Fn::Fn(
					"implementationProvider",

					"ImplementationProvider",
				),

				crate::Support::Field_Fn::Fn(
					"referenceProvider",

					"ReferenceProvider",
				),

				crate::Support::Field_Fn::Fn(
					"codeActionProvider",

					"CodeActionProvider",
				),

				crate::Support::Field_Fn::Fn(
					"documentFormattingEditProvider",

					"DocumentFormattingEditProvider",
				),

				crate::Support::Field_Fn::Fn(
					"linkProvider",

					"DocumentLinkProvider",
				),

				crate::Support::Field_Fn::Fn(
					"inlayHintsProvider",

					"InlayHintsProvider",
				),

				crate::Support::Field_Fn::Fn(
					"documentSemanticTokensProvider",

					"DocumentSemanticTokensProvider",
				),

				crate::Support::Field_Fn::Fn("colorProvider", "ColorProvider"),

				crate::Support::Field_Fn::Fn(
					"documentDropEditProvider",

					"DocumentDropEditProvider",
				),

				crate::Support::Field_Fn::Fn(
					"inlineCompletionsProvider",

					"InlineCompletionItemProvider",
				),
			],

			Methods:Vec::new(),
		}],

		API:Vec::new(),

		Methods:vec![
			crate::Support::Method_Fn::Fn(
				"registerCompletionItemProvider",

				&["registerCompletionItemProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerHoverProvider",

				&["registerHoverProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerDefinitionProvider",

				&["registerDefinitionProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerTypeDefinitionProvider",

				&["registerTypeDefinitionProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerImplementationProvider",

				&["registerImplementationProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerReferenceProvider",

				&["registerReferenceProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerCodeActionsProvider",

				&["registerCodeActionProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerDocumentFormattingEditProvider",

				&["registerDocumentFormattingEditProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerDocumentLinkProvider",

				&["registerDocumentLinkProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerInlayHintsProvider",

				&["registerInlayHintsProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerDocumentSemanticTokensProvider",

				&["registerDocumentSemanticTokensProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerColorProvider",

				&["registerColorProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerDocumentDropEditProvider",

				&["registerDocumentDropEditProvider"],
			),

			crate::Support::Method_Fn::Fn(
				"registerInlineCompletionsProvider",

				&["registerInlineCompletionsProvider"],
			),
		],

		Types:Default::default(),
	}
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::Selfcheck;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
