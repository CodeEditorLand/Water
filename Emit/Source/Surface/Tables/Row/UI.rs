//! # Emit::Tables::Row::UI: Validated UI scenarios and their derived counts
//!
//! ## Contract
//!
//! - Leaf `Row::UI` of `Emit::Tables`; the parent router contract applies.

/// Validated UI scenarios and their derived counts.
pub(crate) struct Struct {

	/// Sorted scenario rows.
	pub(crate) Rows:Vec<UIRow>,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::Tables::Row::UIRow::Struct as UIRow;
