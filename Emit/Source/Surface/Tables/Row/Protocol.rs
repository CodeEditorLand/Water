//! # Emit::Tables::Row::Protocol: Validated protocol shapes, flat methods and counts
//!
//! ## Contract
//!
//! - Leaf `Row::Protocol` of `Emit::Tables`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::Tables::Row::ProtocolCounts::Struct as ProtocolCounts;
use crate::Tables::Row::ProtocolShape::Struct as ProtocolShape;

/// Validated protocol shapes, flat methods and counts.
pub(crate) struct Struct {
	/// Summary counts.
	pub(crate) Counts:ProtocolCounts,

	/// Sorted shapes.
	pub(crate) Shapes:Vec<ProtocolShape>,
}
