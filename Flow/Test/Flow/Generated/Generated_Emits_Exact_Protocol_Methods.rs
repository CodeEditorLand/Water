//! # Flow::Test::Flow::Generated::Generated_Emits_Exact_Protocol_Methods: Generated_Emits_Exact_Protocol_Methods
//!
//! ## Contract
//!
//! - Leaf `Generated::Generated_Emits_Exact_Protocol_Methods` of `Flow::Test::Flow`; the parent router contract applies.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use ::Flow::{Flow, Selfcheck};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Proves generated code emits the fixture variants' exact provider methods
/// verbatim and never their drifted spellings.
#[test]
fn Fn() {
	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	Flow::Entry::Fn::Fn(&Editor, &Dir, 3).expect("flow");

	let Snippet = std::fs::read_to_string(
		Dir.join("Generated").join("Water").join("ILanguageFeaturesService.rs"),
	)
	.expect("generated Rust missing");

	for Method in [
		"$provideWorkspaceSymbols",
		"$provideDocumentSemanticTokens",
		"$resolveRenameLocation",
		"$provideInlineCompletions",
	] {
		assert!(
			Snippet.contains(&format!("\"{Method}\"")),
			"generated snippet missing exact method {Method}"
		);
	}

	for Drifted in [
		"$provideLinkedEditingRange",
		"$provideWorkspaceSymbol",
		"$provideSemanticTokens",
		"$provideRename",
		"$provideInlineCompletion",
		"$provideInlineCompletionItems",
	] {
		assert!(
			!Snippet.contains(&format!("\"{Drifted}\"")),
			"generated snippet contains drifted method {Drifted}"
		);
	}
}
