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
