// Synthetic provider factory: minimal provider methods and resolved sample
// values for every exact VS Code provider type appearing in schema signatures.
// Compiled by Rest at build time (Compile::Probe!) into
// Extension::Synthetic::Provider::Text and appended to extension.js after the
// helper section.

const __WaterSyntheticProviderEntries: { [Key: string]: Array<[string, () => any]> } = {
	"vscode.CodeActionProvider": [["provideCodeActions", () => []]],
	"vscode.DocumentPasteEditProvider": [["provideDocumentPasteEdits", () => []]],
	"vscode.CodeLensProvider": [["provideCodeLenses", () => []]],
	"vscode.DefinitionProvider": [["provideDefinition", () => []]],
	"vscode.DeclarationProvider": [["provideDeclaration", () => []]],
	"vscode.ImplementationProvider": [["provideImplementation", () => []]],
	"vscode.TypeDefinitionProvider": [["provideTypeDefinition", () => []]],
	"vscode.HoverProvider": [["provideHover", () => ({ contents: [] })]],
	"vscode.EvaluatableExpressionProvider": [
		["provideEvaluatableExpression", () => undefined],
	],
	"vscode.InlineValuesProvider": [["provideInlineValues", () => []]],
	"vscode.DocumentHighlightProvider": [
		["provideDocumentHighlights", () => []],
	],
	"vscode.MultiDocumentHighlightProvider": [
		["provideMultiDocumentHighlights", () => new Map()],
	],
	"vscode.LinkedEditingRangeProvider": [
		["provideLinkedEditingRanges", () => ({ ranges: [] })],
	],
	"vscode.ReferenceProvider": [["provideReferences", () => []]],
	"vscode.RenameProvider": [
		["provideRenameEdits", () => __WaterSyntheticWorkspaceEdit()],
	],
	"vscode.NewSymbolNamesProvider": [
		["provideNewSymbolNames", () => []],
	],
	"vscode.DocumentSymbolProvider": [
		["provideDocumentSymbols", () => []],
	],
	"vscode.StructuralDiffProvider": [["provideStructuralDiff", () => []]],
	"vscode.WorkspaceSymbolProvider": [
		["provideWorkspaceSymbols", () => []],
	],
	"vscode.DocumentFormattingEditProvider": [
		["provideDocumentFormattingEdits", () => []],
	],
	"vscode.DocumentRangeFormattingEditProvider": [
		["provideDocumentRangeFormattingEdits", () => []],
	],
	"vscode.OnTypeFormattingEditProvider": [
		["provideOnTypeFormattingEdits", () => []],
	],
	"vscode.DocumentSemanticTokensProvider": [
		["provideDocumentSemanticTokens", () => ({ data: new Uint32Array(0) })],
	],
	"vscode.DocumentRangeSemanticTokensProvider": [
		[
			"provideDocumentRangeSemanticTokens",
			() => ({ data: new Uint32Array(0) }),
		],
	],
	"vscode.SignatureHelpProvider": [
		[
			"provideSignatureHelp",
			() => ({
				signatures: [],

				activeSignature: 0,

				activeParameter: 0,
			}),
		],
	],
	"vscode.CompletionItemProvider": [
		["provideCompletionItems", () => ({ items: [], isIncomplete: false })],
	],
	"vscode.InlineCompletionItemProvider": [
		["provideInlineCompletionItems", () => ({ items: [] })],
	],
	"vscode.DocumentLinkProvider": [["provideDocumentLinks", () => []]],
	"vscode.DocumentColorProvider": [
		["provideDocumentColors", () => []],
		["provideColorPresentations", () => []],
	],
	"vscode.FoldingRangeProvider": [["provideFoldingRanges", () => []]],
	"vscode.SelectionRangeProvider": [["provideSelectionRanges", () => []]],
	"vscode.CallHierarchyProvider": [
		["prepareCallHierarchy", () => undefined],
		["provideCallHierarchyIncomingCalls", () => []],
		["provideCallHierarchyOutgoingCalls", () => []],
	],
	"vscode.TypeHierarchyProvider": [
		["prepareTypeHierarchy", () => undefined],
		["provideTypeHierarchySubtypes", () => []],
		["provideTypeHierarchySupertypes", () => []],
	],
	"vscode.InlayHintsProvider": [["provideInlayHints", () => []]],
	"vscode.DocumentDropEditProvider": [
		["provideDocumentDropEdits", () => []],
	],
};

function __WaterSyntheticProvider(TypeName: string): any {
	const Provider: any = {};

	const Define = (Name: string, Value: any): void => {
		Provider[Name] = function () {
			return Promise.resolve(Value);
		};
	};

	const Entries: Array<[string, () => any]> =
		__WaterSyntheticProviderEntries[TypeName] || [];

	for (const Entry of Entries) {
		Define(Entry[0], Entry[1]());
	}

	if (Object.keys(Provider).length === 0) {
		return new Proxy(Provider, {
			get(Base: any, Key: any) {
				if (typeof Key !== "string") return Base[Key];

				if (Key === "then") return undefined;

				if (
					Key.indexOf("provide") === 0 ||
					Key.indexOf("prepare") === 0 ||
					Key.indexOf("resolve") === 0
				) {
					return function () {
						return Promise.resolve([]);
					};
				}

				return Base[Key];
			},
		});
	}

	return Provider;
}
