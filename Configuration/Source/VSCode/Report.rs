//! # VSCode::Report: counts and Fabric produced from the repository
//!
//! ## Contract
//!
//! - `Struct` holds the counts `VSCode::Parse::Fn` reads from Rest's declared
//!   fact tables (`vscode-dts.json`, `vscode-protocol.json`) or, when those are
//!   absent, parses from `vscode.d.ts` (`Namespaces`, `Declarations`,
//!   `Members`) and `extHost.protocol.ts` (`Shapes`, `DollarMethods`,
//!   `ProxyIdentifiers`, `RegisterMethods`), extension manifests (`Manifests`,
//!   `Commands`, `Languages`, `Grammars`, `Menus`, `Views`, `Configurations`,
//!   `ActivationEvents`) and feature directories (`WorkbenchContribs`,
//!   `EditorContribs`, `PlatformDirs`), plus the built `Fabric` and the
//!   protocol inventory (`Protocol`, from Rest's `vscode-protocol.json` or the
//!   `extHost.protocol.ts` parse) that `CLI::Run::VSCode` writes as
//!   `Protocol.json`.
//!
//! ## Limits
//!
//! - Nothing at this level: a report is the result of a successful parse; it
//!   performs no validation of its own.

/// Result of parsing the VS Code repository.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Namespaces in `vscode.d.ts`.
	pub Namespaces:usize,

	/// Top-level declarations in `vscode.d.ts`.
	pub Declarations:usize,

	/// Namespace members in `vscode.d.ts`.
	pub Members:usize,

	/// `*Shape` interfaces in `extHost.protocol.ts`.
	pub Shapes:usize,

	/// `$` methods in `extHost.protocol.ts`.
	pub DollarMethods:usize,

	/// `createProxyIdentifier` entries.
	pub ProxyIdentifiers:usize,

	/// `$register*` methods.
	pub RegisterMethods:usize,

	/// Extension manifests.
	pub Manifests:usize,

	/// Contributed commands.
	pub Commands:usize,

	/// Contributed languages.
	pub Languages:usize,

	/// Contributed grammars.
	pub Grammars:usize,

	/// Contributed menu items.
	pub Menus:usize,

	/// Contributed views.
	pub Views:usize,

	/// Contributed configurations.
	pub Configurations:usize,

	/// Declared activation events.
	pub ActivationEvents:usize,

	/// Workbench contrib directories.
	pub WorkbenchContribs:usize,

	/// Editor contrib directories.
	pub EditorContribs:usize,

	/// Platform directories.
	pub PlatformDirs:usize,

	/// Fabric built from the parsed repository.
	pub Fabric:crate::Fabric::Struct,

	/// Parsed `extHost.protocol.ts` inventory, including per-shape `$`
	/// methods.
	pub Protocol:Schema::Schema::Inventory::Protocol::Struct,
}
