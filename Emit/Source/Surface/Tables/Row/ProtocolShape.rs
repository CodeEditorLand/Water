//! # Emit::Tables::Row::ProtocolShape: One protocol shape row with its sorted method list
//!
//! ## Contract
//!
//! - Leaf `Row::ProtocolShape` of `Emit::Tables`; the parent router contract
//!   applies.

/// One protocol shape row with its sorted method list.
pub(crate) struct Struct {

	/// Sorted `$` methods declared on the shape.
	pub(crate) Methods:Vec<String>,

	/// Shape name.
	pub(crate) Name:String,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
