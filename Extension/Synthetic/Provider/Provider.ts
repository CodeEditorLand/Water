// Synthetic provider factory: minimal provider methods and resolved sample
// values for every exact VS Code provider type appearing in schema signatures.
// Compiled by Rest at build time (Compile::Probe!) into
// Extension::Synthetic::Provider::Text and appended to extension.js after the
// helper section.

const __WaterSyntheticProviderEntries: {
	[Key: string]: Array<[string, () => any]>;
} = {
	"vscode.CallHierarchyProvider": [
		["prepareCallHierarchy", () => undefined],

		["provideCallHierarchyIncomingCalls", () => []],

		["provideCallHierarchyOutgoingCalls", () => []],
	],

	"vscode.CodeActionProvider": [["provideCodeActions", () => []]],

	"vscode.CodeLensProvider": [["provideCodeLenses", () => []]],

	"vscode.CompletionItemProvider": [
		["provideCompletionItems", () => ({ isIncomplete: false, items: [] })],
	],

	"vscode.DeclarationProvider": [["provideDeclaration", () => []]],

	"vscode.DefinitionProvider": [["provideDefinition", () => []]],

	"vscode.DocumentColorProvider": [
		["provideDocumentColors", () => []],

		["provideColorPresentations", () => []],
	],

	"vscode.DocumentDropEditProvider": [["provideDocumentDropEdits", () => []]],

	"vscode.DocumentFormattingEditProvider": [
		["provideDocumentFormattingEdits", () => []],
	],

	"vscode.DocumentHighlightProvider": [
		["provideDocumentHighlights", () => []],
	],

	"vscode.DocumentLinkProvider": [["provideDocumentLinks", () => []]],

	"vscode.DocumentPasteEditProvider": [
		["provideDocumentPasteEdits", () => []],
	],

	"vscode.DocumentRangeFormattingEditProvider": [
		["provideDocumentRangeFormattingEdits", () => []],
	],

	"vscode.DocumentRangeSemanticTokensProvider": [
		[
			"provideDocumentRangeSemanticTokens",

			() => ({ data: new Uint32Array(0) }),
		],
	],

	"vscode.DocumentSemanticTokensProvider": [
		["provideDocumentSemanticTokens", () => ({ data: new Uint32Array(0) })],
	],

	"vscode.DocumentSymbolProvider": [["provideDocumentSymbols", () => []]],

	"vscode.EvaluatableExpressionProvider": [
		["provideEvaluatableExpression", () => undefined],
	],

	"vscode.FoldingRangeProvider": [["provideFoldingRanges", () => []]],

	"vscode.HoverProvider": [["provideHover", () => ({ contents: [] })]],

	"vscode.ImplementationProvider": [["provideImplementation", () => []]],

	"vscode.InlayHintsProvider": [["provideInlayHints", () => []]],

	"vscode.InlineCompletionItemProvider": [
		["provideInlineCompletionItems", () => ({ items: [] })],
	],

	"vscode.InlineValuesProvider": [["provideInlineValues", () => []]],

	"vscode.LinkedEditingRangeProvider": [
		["provideLinkedEditingRanges", () => ({ ranges: [] })],
	],

	"vscode.MultiDocumentHighlightProvider": [
		["provideMultiDocumentHighlights", () => new Map()],
	],

	"vscode.NewSymbolNamesProvider": [["provideNewSymbolNames", () => []]],

	"vscode.OnTypeFormattingEditProvider": [
		["provideOnTypeFormattingEdits", () => []],
	],

	"vscode.ReferenceProvider": [["provideReferences", () => []]],

	"vscode.RenameProvider": [
		["provideRenameEdits", () => __WaterSyntheticWorkspaceEdit()],
	],

	"vscode.SelectionRangeProvider": [["provideSelectionRanges", () => []]],

	"vscode.SignatureHelpProvider": [
		[
			"provideSignatureHelp",

			() => ({
				activeParameter: 0,

				activeSignature: 0,

				signatures: [],
			}),
		],
	],

	"vscode.StructuralDiffProvider": [["provideStructuralDiff", () => []]],

	"vscode.TypeDefinitionProvider": [["provideTypeDefinition", () => []]],

	"vscode.TypeHierarchyProvider": [
		["prepareTypeHierarchy", () => undefined],

		["provideTypeHierarchySubtypes", () => []],

		["provideTypeHierarchySupertypes", () => []],
	],

	"vscode.WorkspaceSymbolProvider": [["provideWorkspaceSymbols", () => []]],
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
