/**
 * # Water/Extension/Synthetic/Provider/Provider.ts: synthetic provider factory for schema provider types
 *
 * @module Water/Extension/Synthetic/Provider
 *
 * ## Contract
 *
 * - `__WaterSyntheticProviderEntries`: maps each exact `vscode.*Provider` type to its minimal provider methods and resolved sample return values.
 * - `__WaterSyntheticProvider(<TypeName>) -> any`: returns a provider whose listed methods resolve to the sample values, or a Proxy that resolves `provide*`/`prepare*`/`resolve*` methods to `[]`.
 * - `MUST` leave `then` undefined on the fallback Proxy so the object is not treated as a thenable.
 *
 * ## Limits
 *
 * - Compiled by Rest at build time into `Extension::Synthetic::Provider::Text` and appended after the helper section.
 * - Not a runnable module on its own; methods not listed for a known provider type are absent.
 */

/** Minimal methods and sample results for each schema provider type. */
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

/** Build a minimal provider object for one schema provider type name. */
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
