declare const vscode: any;

declare const extHostLanguageFeatures: any;

declare const extension: any;

declare function checkSelector(selector: any): any;

const languages: typeof vscode.languages = {
	registerHoverProvider(
		selector: vscode.DocumentSelector,

		provider: vscode.HoverProvider,
	): vscode.Disposable {
		return extHostLanguageFeatures.registerHoverProvider();
	},
};
