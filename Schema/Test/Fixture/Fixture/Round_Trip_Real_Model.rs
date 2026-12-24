//! # Schema::Test::Fixture::Fixture::Round_Trip_Real_Model: Round_Trip_Real_Model
//!
//! ## Contract
//!
//! - Leaf `Fixture::Round_Trip_Real_Model` of `Schema::Test::Fixture`; the parent router contract applies.

#[test]
fn Fn() {
	let Model = crate::Support::Real_Model::Fn();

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
	assert_eq!(Interface.Methods[0].Signature, crate::Support::NOTEBOOK_SIGNATURE::Const);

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

use std::path::{Path, PathBuf};

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
