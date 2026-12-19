type LanguageFeatureRegistry<T> = unknown;

type CompletionItemProvider = unknown;

export interface ILanguageFeaturesService {
	readonly _serviceBrand: undefined;

	readonly completionProvider: LanguageFeatureRegistry<CompletionItemProvider>;
}
