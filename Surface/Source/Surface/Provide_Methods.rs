//! # Surface::Surface::Provide_Methods: variant -> provider protocol method
//!
//! ## Contract
//!
//! - `Fn() -> &'static [(&'static str, &'static str)]`: the
//!   `ProviderType::Enum` variant -> exact `extHost.protocol.ts`
//!   `ExtHostLanguageFeaturesShape` method for the primary provider call.
//!
//! ## Limits
//!
//! - Variants whose provider surface has several protocol methods or a
//!   non-language-feature shape are absent.

/// The `ProviderType::Enum` variant -> exact `extHost.protocol.ts`
/// `ExtHostLanguageFeaturesShape` method for the primary provider call.
///
/// Variants whose provider surface has several protocol methods (hierarchy
/// traversal) or a non-language-feature shape are absent; callers use explicit
/// protocol methods for those.
pub fn Fn() -> &'static [(&'static str, &'static str)] {

	&[
		("Completion", "$provideCompletionItems"),

		("Hover", "$provideHover"),

		("SignatureHelp", "$provideSignatureHelp"),

		("Definition", "$provideDefinition"),

		("TypeDefinition", "$provideTypeDefinition"),

		("Implementation", "$provideImplementation"),

		("References", "$provideReferences"),

		("DocumentHighlight", "$provideDocumentHighlights"),

		("DocumentSymbol", "$provideDocumentSymbols"),

		("WorkspaceSymbol", "$provideWorkspaceSymbols"),

		("CodeAction", "$provideCodeActions"),

		("CodeLens", "$provideCodeLenses"),

		("DocumentFormatting", "$provideDocumentFormattingEdits"),

		("DocumentRangeFormatting", "$provideDocumentRangeFormattingEdits"),

		("OnTypeFormatting", "$provideOnTypeFormattingEdits"),

		("Rename", "$provideRenameEdits"),

		("DocumentLink", "$provideDocumentLinks"),

		("Color", "$provideDocumentColors"),

		("FoldingRange", "$provideFoldingRanges"),

		("Declaration", "$provideDeclaration"),

		("SelectionRange", "$provideSelectionRanges"),

		("InlayHint", "$provideInlayHints"),

		("SemanticTokens", "$provideDocumentSemanticTokens"),

		("DocumentRangeSemanticTokens", "$provideDocumentRangeSemanticTokens"),

		("LinkedEditingRange", "$provideLinkedEditingRanges"),

		("EvaluatableExpression", "$provideEvaluatableExpression"),

		("InlineValues", "$provideInlineValues"),

		("DocumentPasteEdit", "$providePasteEdits"),

		("DocumentDropEdit", "$provideDocumentOnDropEdits"),

		("InlineCompletion", "$provideInlineCompletions"),

		("MultiDocumentHighlight", "$provideMultiDocumentHighlights"),

		("NewSymbolNames", "$provideNewSymbolNames"),

		("StructuralDiff", "$provideStructuralDiff"),
	]
}
