export interface ILanguageFeaturesService {
	readonly _serviceBrand: undefined;

	readonly hoverProvider: LanguageFeatureRegistry<HoverProvider>;

	readonly codeActionProvider: LanguageFeatureRegistry<CodeActionProvider>;

	readonly documentDropEditProvider: LanguageFeatureRegistry<DocumentDropEditProvider>;

	setNotebookTypeResolver(resolver: NotebookInfoResolver | undefined): void;
}
