//! # Schema::Test::Fixture::Support::MINIMAL_EXTHOST: MINIMAL_EXTHOST

//! ## Contract
//!
//! - Leaf `Support::MINIMAL_EXTHOST` of `Schema::Test::Fixture`; the parent
//!   router contract applies.

/// Expected `extHost.api.impl.ts` text for the minimal model.
pub const Const:&str = concat!(
	"declare const vscode: any;\n",

	"declare const extHostLanguageFeatures: any;\n",

	"declare const extension: any;\n",

	"declare function checkSelector(selector: any): any;\n",

	"const languages: typeof vscode.languages = { registerHoverProvider(selector: \
	 vscode.DocumentSelector, provider: \
	 vscode.HoverProvider): vscode.Disposable {\n",
	"\treturn extHostLanguageFeatures.registerHoverProvider();\n",

	"} };\n",
);
