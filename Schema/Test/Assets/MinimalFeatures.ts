/**
 * # Water/Schema/Test/Assets/MinimalFeatures.ts: minimal language-features type fixture
 *
 * @module Water/Schema/Test/Assets/MinimalFeatures
 *
 * ## Contract
 *
 * - `LanguageFeatureRegistry<T>` and `HoverProvider`: placeholder type aliases.
 * - `ILanguageFeaturesService`: declares a `hoverProvider` registry and `setNotebookTypeResolver(<Resolver>)`.
 *
 * ## Limits
 *
 * - Test asset only: `NotebookInfoResolver` is referenced but not declared here; types are structural stubs.
 */

/** Placeholder registry type. */
type LanguageFeatureRegistry<T> = unknown;

/** Placeholder hover provider type. */
type HoverProvider = unknown;

/** Minimal language-features service surface. */
interface ILanguageFeaturesService {

	readonly hoverProvider: LanguageFeatureRegistry<HoverProvider>;

	setNotebookTypeResolver(resolver: NotebookInfoResolver | undefined): void;
}
