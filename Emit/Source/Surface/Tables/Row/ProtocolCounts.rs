//! # Emit::Tables::Row::ProtocolCounts: Summary counts copied from `Protocol.json`
//!
//! ## Contract
//!
//! - Leaf `Row::ProtocolCounts` of `Emit::Tables`; the parent router contract
//!   applies.

/// Summary counts copied from `Protocol.json`.
pub(crate) struct Struct {

	/// Number of `$` method declarations.
	pub(crate) DollarMethods:usize,

	/// Number of proxy identifiers.
	pub(crate) ProxyIdentifiers:usize,

	/// Number of `register*` methods.
	pub(crate) RegisterMethods:usize,

	/// Number of shapes present in `shapeMethods`.
	pub(crate) ShapeMethods:usize,

	/// Number of declared shape names.
	pub(crate) ShapeNames:usize,

	/// Number of declared shapes.
	pub(crate) Shapes:usize,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
