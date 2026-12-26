//! # Surface::Surface::Variant_Fields: variant -> schema field table
//!
//! ## Contract
//!
//! - `Fn() -> &'static [(&'static str, &'static str)]`: the
//!   `ProviderType::Enum` variant -> exact `ILanguageFeaturesService` field
//!   table.
//!
//! ## Limits
//!
//! - Variants absent here have no language-feature schema field and fall
//!   through to `_ => None`.

/// The `ProviderType::Enum` variant -> exact VS Code `ILanguageFeaturesService`
/// field table. Variants absent here have no language-feature schema field and
/// fall through to `_ => None`.
pub fn Fn() -> &'static [(&'static str, &'static str)] {

	&[
		("Completion", "completionProvider"),

		("Hover", "hoverProvider"),

		("SignatureHelp", "signatureHelpProvider"),

		("Definition", "definitionProvider"),

		("TypeDefinition", "typeDefinitionProvider"),

		("Implementation", "implementationProvider"),

		("References", "referenceProvider"),

		("DocumentHighlight", "documentHighlightProvider"),

		("DocumentSymbol", "documentSymbolProvider"),

		("CodeAction", "codeActionProvider"),

		("CodeLens", "codeLensProvider"),

		("DocumentFormatting", "documentFormattingEditProvider"),

		("DocumentRangeFormatting", "documentRangeFormattingEditProvider"),

		("OnTypeFormatting", "onTypeFormattingEditProvider"),

		("Rename", "renameProvider"),

		("DocumentLink", "linkProvider"),

		("Color", "colorProvider"),

		("FoldingRange", "foldingRangeProvider"),

		("Declaration", "declarationProvider"),

		("SelectionRange", "selectionRangeProvider"),

		("InlayHint", "inlayHintsProvider"),

		("SemanticTokens", "documentSemanticTokensProvider"),

		("DocumentRangeSemanticTokens", "documentRangeSemanticTokensProvider"),

		("LinkedEditingRange", "linkedEditingRangeProvider"),

		("EvaluatableExpression", "evaluatableExpressionProvider"),

		("InlineValues", "inlineValuesProvider"),

		("DocumentPasteEdit", "documentPasteEditProvider"),

		("DocumentDropEdit", "documentDropEditProvider"),

		("InlineCompletion", "inlineCompletionsProvider"),

		("MultiDocumentHighlight", "multiDocumentHighlightProvider"),

		("NewSymbolNames", "newSymbolNamesProvider"),

		("StructuralDiff", "structuralDiffProvider"),
	]
}
