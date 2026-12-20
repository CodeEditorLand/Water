/**
 * # Water/Schema/Test/Fixtures/languageFeatures.ts: fixture language-features service interface
 *
 * @module Water/Schema/Test/Fixtures/languageFeatures
 *
 * ## Contract
 *
 * - `ILanguageFeaturesService`: declares the `hoverProvider`, `codeActionProvider` and `documentDropEditProvider` registries plus `setNotebookTypeResolver`.
 * - `MUST` carry `_serviceBrand: undefined` so the interface stays nominally distinct.
 *
 * ## Limits
 *
 * - Declaration only: no implementation; test fixture for schema analysis.
 */

/** Language-feature registries and notebook-type resolver hook of the fixture workbench service. */
export interface ILanguageFeaturesService {

	/** Nominal brand that keeps this interface structurally distinct. */
	readonly _serviceBrand: undefined;

	/** Registry of hover providers. */
	readonly hoverProvider: LanguageFeatureRegistry<HoverProvider>;

	/** Registry of code action providers. */
	readonly codeActionProvider: LanguageFeatureRegistry<CodeActionProvider>;

	/** Registry of document drop edit providers. */
	readonly documentDropEditProvider: LanguageFeatureRegistry<DocumentDropEditProvider>;

	/** Sets the resolver that maps notebook types to notebook information, or clears it with `undefined`. */
	setNotebookTypeResolver(resolver: NotebookInfoResolver | undefined): void;
}
