//! # Schema::Test::Fixture::Support::HOVER_SIGNATURE: HOVER_SIGNATURE

//! ## Contract
//!
//! - Leaf `Support::HOVER_SIGNATURE` of `Schema::Test::Fixture`; the parent
//!   router contract applies.

/// Exact `registerHoverProvider` signature expected in the minimal fixture.
pub const Const:&str = concat!(
	"registerHoverProvider(selector: vscode.DocumentSelector, ",

	"provider: vscode.HoverProvider): vscode.Disposable"
);
