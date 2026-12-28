//! # Surface::Test::Surface::Surface::Fn_Derives_Exact_Names: Fn_Derives_Exact_Names
//!
//! ## Contract
//!
//! - Leaf `Surface::Fn_Derives_Exact_Names` of `Surface::Test::Surface`; the
//!   parent router contract applies.

/// Asserts the fixture ProviderType derives 14 exact map entries and
/// `ILanguageFeaturesService.rs`/`.json` with omitted variants absent.
#[test]
fn Fn() {

	let Model = crate::Support::Real_Model::Fn();

	let (_Root, Common, Mountain, WaterDir) = crate::Support::Tree::Fn(&Model);

	assert_eq!(
		Surface::Fn::Fn(&Common, &Mountain, &WaterDir)
			.expect("surface generated"),

		14
	);

	let JSON = WaterDir
		.join("Generated")
		.join("Water")
		.join("ILanguageFeaturesService.json");

	assert!(JSON.is_file(), "schema-derived artifact JSON missing");

	let Value = JSON::Read::Fn(&JSON).expect("generated JSON parses");

	let Object = Value.as_object().expect("generated map is an object");

	assert_eq!(Object.len(), 14);

	for (Key, SurfacePath) in [
		(
			"completionProvider",

			"VSCodeAPI/languages/registerCompletionItemProvider",
		),

		("hoverProvider", "VSCodeAPI/languages/registerHoverProvider"),

		(
			"definitionProvider",

			"VSCodeAPI/languages/registerDefinitionProvider",
		),

		(
			"typeDefinitionProvider",

			"VSCodeAPI/languages/registerTypeDefinitionProvider",
		),

		(
			"implementationProvider",

			"VSCodeAPI/languages/registerImplementationProvider",
		),

		("referenceProvider", "VSCodeAPI/languages/registerReferenceProvider"),

		(
			"codeActionProvider",

			"VSCodeAPI/languages/registerCodeActionsProvider",
		),

		(
			"documentFormattingEditProvider",

			"VSCodeAPI/languages/registerDocumentFormattingEditProvider",
		),

		("linkProvider", "VSCodeAPI/languages/registerDocumentLinkProvider"),

		(
			"inlayHintsProvider",

			"VSCodeAPI/languages/registerInlayHintsProvider",
		),

		(
			"documentSemanticTokensProvider",

			"VSCodeAPI/languages/registerDocumentSemanticTokensProvider",
		),

		("colorProvider", "VSCodeAPI/languages/registerColorProvider"),

		(
			"documentDropEditProvider",

			"VSCodeAPI/languages/registerDocumentDropEditProvider",
		),

		(
			"inlineCompletionsProvider",

			"VSCodeAPI/languages/registerInlineCompletionItemProvider",
		),
	] {
		assert_eq!(
			Object.get(Key).and_then(|Value| Value.as_str()),

			Some(SurfacePath),

			"wrong surface for field {Key}"
		);
	}

	for Key in [
		"Hover",

		"Completion",

		"hover",

		"CallHierarchy",

		"WorkspaceSymbol",

		"FileDecoration",

		"FeatureSurface",
	] {
		assert!(!Object.contains_key(Key), "unexpected non-schema key {Key}");
	}

	let Snippet = std::fs::read_to_string(
		WaterDir
			.join("Generated")
			.join("Water")
			.join("ILanguageFeaturesService.rs"),
	)
	.expect("generated Rust missing");

	assert!(Snippet.contains("pub fn ILanguageFeaturesService"));

	for Needle in [
		"ProviderType::Enum::Hover",

		"VSCodeAPI/languages/registerHoverProvider",

		"ProviderType::Enum::Completion",

		"VSCodeAPI/languages/registerCompletionItemProvider",

		"ProviderType::Enum::CodeAction",

		"VSCodeAPI/languages/registerCodeActionsProvider",

		"ProviderType::Enum::InlineCompletion",

		"VSCodeAPI/languages/registerInlineCompletionItemProvider",

		"ProviderType::Enum::DocumentLink",

		"VSCodeAPI/languages/registerDocumentLinkProvider",

		"$provideInlineCompletions",

		"$provideDocumentSemanticTokens",

		"$provideWorkspaceSymbols",

		"$resolveRenameLocation",

		"_ => None",
	] {
		assert!(Snippet.contains(Needle), "generated snippet missing {Needle}");
	}

	for Omitted in ["FileDecoration"] {
		assert!(
			!Snippet.contains(Omitted),

			"variant without a schema field must be omitted: {Omitted}"
		);
	}

	// A stale output that cannot be removed must refuse generation instead of
	// being silently ignored; a directory named like a stale artifact cannot be
	// removed as a file on any supported platform.
	let Stale = WaterDir.join("Generated").join("Water").join("Stale.rs");

	std::fs::create_dir_all(&Stale).expect("create unremovable stale entry");

	let Error = Surface::Fn::Fn(&Common, &Mountain, &WaterDir)
		.expect_err("unremovable stale output must refuse generation");

	assert!(
		Error.contains("Generated_Clear_Failed:"),

		"unexpected error: {Error}"
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use tempfile::TempDir;

use Schema::{Fixture, Schema::Shape::Model::Struct as Model};

use Hosted::JSON;

use Surface::Surface;
