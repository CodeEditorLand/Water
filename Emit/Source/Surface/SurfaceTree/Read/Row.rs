//! # Emit::SurfaceTree::Read::Row: One shared surface identity row read from `SurfaceTable.json`
//!
//! ## Contract
//!
//! - Leaf `Read::Row` of `Emit::SurfaceTree`; the parent router contract
//!   applies.

/// One shared surface identity row read from `SurfaceTable.json`.
pub(crate) struct Struct {

	/// Exact surface identity.
	pub(crate) ID:String,

	/// Canonical surface identity.
	pub(crate) Surface:String,

	/// Callable or field.
	pub(crate) Kind:String,

	/// Owning interface, namespace or path prefix.
	pub(crate) Namespace:String,

	/// Leaf name.
	pub(crate) Name:String,

	/// Whether the schema declares the identity.
	pub(crate) Declared:bool,

	/// Whether the dictionary observes the identity.
	pub(crate) Observed:bool,
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

use Syntactic::TypeScript::Machine;
