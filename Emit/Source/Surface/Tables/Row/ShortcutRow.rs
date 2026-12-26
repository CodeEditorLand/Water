//! # Emit::Tables::Row::ShortcutRow: One shortcut entry row: a surface plus one `(Args, Result)` pair
//!
//! ## Contract
//!
//! - Leaf `Row::ShortcutRow` of `Emit::Tables`; the parent router contract
//!   applies.

/// One shortcut entry row: a surface plus one `(Args, Result)` pair.
pub(crate) struct Struct {

	/// Serialized argument JSON.
	pub(crate) Args:String,

	/// Shortcut kind (`default`, `grammar`, `handler` or `pure`).
	pub(crate) Kind:String,

	/// Dispatch provider.
	pub(crate) Provider:String,

	/// Serialized result JSON.
	pub(crate) Result:String,

	/// Exact surface identity.
	pub(crate) Surface:String,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
