// @ts-nocheck
const languages: typeof vscode.languages = {
	registerCompletionItemProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.CompletionItemProvider,
		...triggerCharacters: string[]
	): vscode.Disposable {
		return extHostLanguageFeatures.registerCompletionItemProvider(
			extension,
			checkSelector(selector),
			provider,
			triggerCharacters,
		);
	},

	registerHoverProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.HoverProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerHoverProvider(
			extension,
			checkSelector(selector),
			provider,
			extension.identifier,
		);
	},

	registerDefinitionProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.DefinitionProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerDefinitionProvider(
			extension,
			checkSelector(selector),
			provider,
		);
	},

	registerTypeDefinitionProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.TypeDefinitionProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerTypeDefinitionProvider(
			extension,
			checkSelector(selector),
			provider,
		);
	},

	registerImplementationProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.ImplementationProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerImplementationProvider(
			extension,
			checkSelector(selector),
			provider,
		);
	},

	registerReferenceProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.ReferenceProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerReferenceProvider(
			extension,
			checkSelector(selector),
			provider,
		);
	},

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

	registerDocumentFormattingEditProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.DocumentFormattingEditProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerDocumentFormattingEditProvider(
			extension,
			checkSelector(selector),
			provider,
		);
	},

	registerDocumentLinkProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.DocumentLinkProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerDocumentLinkProvider(
			extension,
			checkSelector(selector),
			provider,
		);
	},

	registerInlayHintsProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.InlayHintsProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerInlayHintsProvider(
			extension,
			selector,
			provider,
		);
	},

	registerDocumentSemanticTokensProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.DocumentSemanticTokensProvider,
		legend: vscode.SemanticTokensLegend,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerDocumentSemanticTokensProvider(
			extension,
			checkSelector(selector),
			provider,
			legend,
		);
	},

	registerColorProvider(
		selector: vscode.DocumentSelector,
		provider: vscode.DocumentColorProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerColorProvider(
			extension,
			checkSelector(selector),
			provider,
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
};
