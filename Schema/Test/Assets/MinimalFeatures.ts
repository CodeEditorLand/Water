type LanguageFeatureRegistry<T> = unknown;

type HoverProvider = unknown;

interface ILanguageFeaturesService {
	readonly hoverProvider: LanguageFeatureRegistry<HoverProvider>;

	setNotebookTypeResolver(resolver: NotebookInfoResolver | undefined): void;
}
