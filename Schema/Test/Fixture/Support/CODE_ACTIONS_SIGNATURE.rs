//! # Schema::Test::Fixture::Support::CODE_ACTIONS_SIGNATURE: CODE_ACTIONS_SIGNATURE

//! ## Contract
//!
//! - Leaf `Support::CODE_ACTIONS_SIGNATURE` of `Schema::Test::Fixture`; the
//!   parent router contract applies.

/// Exact `registerCodeActionsProvider` signature expected in the fixture.
pub const Const:&str = concat!(
	"registerCodeActionsProvider(selector: vscode.DocumentSelector, ",

	"provider: vscode.CodeActionProvider, ",

	"metadata?: vscode.CodeActionProviderMetadata): vscode.Disposable"
);
