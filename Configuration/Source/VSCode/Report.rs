//! # VSCode::Report: counts and Fabric produced from the repository
//!
//! ## What this is
//!
//! The struct produced by `VSCode::Parse::Fn`: counts parsed from the VS Code
//! tree plus the built `Fabric::Struct` (ports, wires, weave).
//!
//! ## What it refuses
//!
//! - Nothing: a report is the result of a successful parse.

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
}
