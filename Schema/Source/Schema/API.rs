//! # Schema::Schema::API: exported `vscode.d.ts` API functions
//!
//! ## What this is
//!
//! Declares the API parsing children (`Parse`, `Module`, `Namespace`,
//! `Namespace_Body`, `Add`, `Params`, `Pattern_Name`) and owns the `Struct`
//! shape of one exported VS Code API function.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   parse refusals.

/// Add one exported function declaration as an API entry.
pub mod Add;

/// Walk a module block for exported namespaces.
pub mod Module;

/// Read one namespace declaration.
pub mod Namespace;

/// Walk a namespace body for exported functions.
pub mod Namespace_Body;

/// Read API function parameters.
pub mod Params;

/// Parse `vscode.d.ts` API functions.
pub mod Parse;

/// Read an exact binding pattern name.
pub mod Pattern_Name;

use serde::{Deserialize, Serialize};

/// One exported VS Code API function from `vscode.d.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Exact namespace name (`window`, `workspace`, `commands`, ...).
	pub Namespace:String,

	/// Exact function name (`showInformationMessage`, `openTextDocument`,
	/// ...).
	pub Name:String,

	/// Parameters in source order, including a trailing rest parameter.
	pub Params:Vec<super::API_Param>,

	/// Exact return type text from the AST (`Thenable<T | undefined>`).
	pub Returns:String,
}
