type LanguageFeatureRegistry<T> = unknown;

type CompletionItemProvider = unknown;

type HoverProvider = unknown;

type DefinitionProvider = unknown;

type TypeDefinitionProvider = unknown;

type ImplementationProvider = unknown;

type ReferenceProvider = unknown;

type CodeActionProvider = unknown;

type DocumentFormattingEditProvider = unknown;

type LinkProvider = unknown;

type InlayHintsProvider = unknown;

type DocumentSemanticTokensProvider = unknown;

type DocumentColorProvider = unknown;

type DocumentDropEditProvider = unknown;

type InlineCompletionsProvider = unknown;

type NotebookInfoResolver = unknown;

export interface ILanguageFeaturesService {
	readonly _serviceBrand: undefined;

	readonly completionProvider: LanguageFeatureRegistry<CompletionItemProvider>;

	readonly hoverProvider: LanguageFeatureRegistry<HoverProvider>;

	readonly definitionProvider: LanguageFeatureRegistry<DefinitionProvider>;

	readonly typeDefinitionProvider: LanguageFeatureRegistry<TypeDefinitionProvider>;

	readonly implementationProvider: LanguageFeatureRegistry<ImplementationProvider>;

	readonly referenceProvider: LanguageFeatureRegistry<ReferenceProvider>;

	readonly codeActionProvider: LanguageFeatureRegistry<CodeActionProvider>;

	readonly documentFormattingEditProvider: LanguageFeatureRegistry<DocumentFormattingEditProvider>;

	readonly linkProvider: LanguageFeatureRegistry<LinkProvider>;

	readonly inlayHintsProvider: LanguageFeatureRegistry<InlayHintsProvider>;

	readonly documentSemanticTokensProvider: LanguageFeatureRegistry<DocumentSemanticTokensProvider>;

	readonly colorProvider: LanguageFeatureRegistry<DocumentColorProvider>;

	readonly documentDropEditProvider: LanguageFeatureRegistry<DocumentDropEditProvider>;

	readonly inlineCompletionsProvider: LanguageFeatureRegistry<InlineCompletionsProvider>;

	setNotebookTypeResolver(resolver: NotebookInfoResolver | undefined): void;
}
