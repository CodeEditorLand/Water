/**
 * # Water/Schema/Test/Fixtures/extHost.api.impl.ts: fixture `vscode.languages` and `vscode.window` implementations for schema analysis
 *
 * @module Water/Schema/Test/Fixtures/extHost.api.impl
 *
 * ## Contract
 *
 * - `languages`: fixture `vscode.languages` object; `registerCodeActionsProvider`, `registerDocumentPasteEditProvider` and `registerInlineCompletionItemProvider` forward the `checkSelector`-checked selector, provider and metadata to `extHostLanguageFeatures`, and `registerDocumentDropEditProvider` forwards the raw selector; each returns the callee's `Disposable`.
 * - `languages.otherMethod()`: forwards to `extHostLanguageFeatures.registerShouldNotAppear()`.
 * - `window`: fixture `vscode.window` object; `registerTreeDataProvider` forwards `viewId`, provider and the extension to `extHostTreeViews` and returns its `Disposable`.
 *
 * ## Limits
 *
 * - Test fixture only: it does not implement the full `vscode.languages` or `vscode.window` surface.
 */

/** Fixture `vscode.languages` object that delegates every registration to `extHostLanguageFeatures`. */
const languages: typeof vscode.languages = {

	registerCodeActionsProvider(
		selector: vscode.DocumentSelector,

		provider: vscode.CodeActionProvider,

		metadata?: vscode.CodeActionProviderMetadata,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerCodeActionProvider(
			extension,

			checkSelector(selector),

			provider,

			metadata,
		);
	},

	registerDocumentPasteEditProvider: (
		selector: vscode.DocumentSelector,

		provider: vscode.DocumentPasteEditProvider,

		metadata: vscode.DocumentPasteProviderMetadata,
	): vscode.Disposable => {
		return extHostLanguageFeatures.registerDocumentPasteEditProvider(
			extension,

			checkSelector(selector),

			provider,

			metadata,
		);
	},

	registerInlineCompletionItemProvider(
		selector: vscode.DocumentSelector,

		provider: vscode.InlineCompletionItemProvider,

		metadata?: vscode.InlineCompletionItemProviderMetadata,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerInlineCompletionsProvider(
			extension,

			checkSelector(selector),

			provider,

			metadata,
		);
	},

	registerDocumentDropEditProvider(
		selector: vscode.DocumentSelector,

		provider: vscode.DocumentDropEditProvider,

		metadata?: vscode.DocumentDropEditProviderMetadata,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerDocumentOnDropEditProvider(
			extension,

			selector,

			provider,

			metadata,
		);
	},

	otherMethod() {
		return extHostLanguageFeatures.registerShouldNotAppear();
	},
};

/** Fixture `vscode.window` object that delegates tree-view registration to `extHostTreeViews`. */
const window: typeof vscode.window = {

	registerTreeDataProvider(
		viewId: string,

		treeDataProvider: vscode.TreeDataProvider<any>,
	): vscode.Disposable {
		return extHostTreeViews.registerTreeDataProvider(
			viewId,

			treeDataProvider,

			extension,
		);
	},
};
