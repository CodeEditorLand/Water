/**
 * # Water/Schema/Test/Assets/MinimalExtHost.ts: minimal ext-host language-feature fixture
 *
 * @module Water/Schema/Test/Assets/MinimalExtHost
 *
 * ## Contract
 *
 * - `languages`: fixture `vscode.languages` object exposing `registerHoverProvider`, which delegates to `extHostLanguageFeatures.registerHoverProvider()`.
 *
 * ## Limits
 *
 * - Test asset only: declares ambient globals (`vscode`, `extHostLanguageFeatures`, `extension`, `checkSelector`) and ignores its parameters.
 */

/** Ambient VS Code API used by the fixture. */
declare const vscode: any;

/** Ambient ext-host language features registry. */
declare const extHostLanguageFeatures: any;

/** Ambient extension handle. */
declare const extension: any;

/** Ambient selector check helper. */
declare function checkSelector(selector: any): any;

/** Fixture languages API with one hover-provider registration method. */
const languages: typeof vscode.languages = {

	registerHoverProvider(
		selector: vscode.DocumentSelector,

		provider: vscode.HoverProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerHoverProvider();
	},
};
