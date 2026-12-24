//! # Surface::Test::Surface::Gate::Protocol_Gate_Requires_Exact_Methods: Protocol_Gate_Requires_Exact_Methods
//!
//! ## Contract
//!
//! - Leaf `Gate::Protocol_Gate_Requires_Exact_Methods` of `Surface::Test::Surface`; the parent router contract applies.

/// Asserts the five previously drifted provider methods are exact
/// `ExtHostLanguageFeaturesShape` methods and drifted spellings are refused.
#[test]
fn Fn() {
	let Repo = crate::Support::Repo::Fn();

	let ProtocolPath = Repo.join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/",
		"api/common/extHost.protocol.ts"
	));

	let Text =
		std::fs::read_to_string(&ProtocolPath).expect("protocol readable");

	let Inventory =
		::Schema::Schema::Inventory::Parse::Protocol::Fn(&Text, &ProtocolPath)
			.expect("protocol parses");

	let Shape_Methods = &Inventory.Shape_Methods;

	for (Variant, Method) in [
		("LinkedEditingRange", "$provideLinkedEditingRanges"),
		("WorkspaceSymbol", "$provideWorkspaceSymbols"),
		("SemanticTokens", "$provideDocumentSemanticTokens"),
		("InlineCompletion", "$provideInlineCompletions"),
	] {
		assert_eq!(
			Surface::Provide_Methods::Fn()
				.iter()
				.find(|(Name, _)| *Name == Variant)
				.map(|(_, Method)| *Method),
			Some(Method),
			"wrong method for {Variant}"
		);
	}

	assert_eq!(
		Surface::Prepare_Methods::Fn()
			.iter()
			.find(|(Name, _)| *Name == "PrepareRename")
			.map(|(_, Method)| *Method),
		Some("$resolveRenameLocation")
	);

	Surface::Gate_Protocol::Fn(
		&{
			let Eliminated:BBTreeMap<String, String> =
				Surface::Provide_Methods::Fn()
					.iter()
					.map(|(Variant, Method)| {
						((*Variant).to_string(), (*Method).to_string())
					})
					.collect();

			Eliminated
		},
		Shape_Methods,
		"ExtHostLanguageFeaturesShape",
	)
	.expect("exact provide methods pass");

	Surface::Gate_Protocol::Fn(
		&{
			let Eliminated:BBTreeMap<String, String> =
				Surface::Prepare_Methods::Fn()
					.iter()
					.map(|(Operation, Method)| {
						((*Operation).to_string(), (*Method).to_string())
					})
					.collect();

			Eliminated
		},
		Shape_Methods,
		"ExtHostLanguageFeaturesShape",
	)
	.expect("exact prepare methods pass");

	for (Key, Method) in [
		("LinkedEditingRange", "$provideLinkedEditingRange"),
		("WorkspaceSymbol", "$provideWorkspaceSymbol"),
		("SemanticTokens", "$provideSemanticTokens"),
		("Rename", "$provideRename"),
		("InlineCompletion", "$provideInlineCompletion"),
		("InlineCompletion", "$provideInlineCompletionItems"),
		("PrepareRename", "$provideRename"),
	] {
		let mut Bad = BBTreeMap::new();

		Bad.insert(Key.to_string(), Method.to_string());

		let Error = Surface::Gate_Protocol::Fn(
			&Bad,
			Shape_Methods,
			"ExtHostLanguageFeaturesShape",
		)
		.expect_err("drifted method must be refused");

		assert!(Error.contains("Naming gate refused"), "{Error}");

		assert!(Error.contains(Method), "{Error}");
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use tempfile::TempDir;

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Model::Struct as Model;

use Hosted::JSON;

use ::Surface::Surface;
