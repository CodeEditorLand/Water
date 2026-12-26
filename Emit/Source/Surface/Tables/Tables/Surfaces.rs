//! # Emit::Tables::Tables::Surfaces: sorted unique surface names
//!
//! ## Contract
//!
//! - Leaf `Tables::Surfaces` of `Emit::Tables`; the parent router contract
//!   applies.

impl Struct {

	/// Returns the sorted unique surface names carried by the optional policy
	/// and shortcut tables; UI scenarios and protocol shapes are not surface
	/// rows.
	pub fn Surfaces(&self) -> Vec<String> {
		let mut Out:BBTreeSet<String> = BBTreeSet::new();

		if let Some(Rows) = &self.Policy {
			for Row in Rows {
				Out.insert(Row.Surface.clone());
			}
		}

		if let Some(Rows) = &self.Shortcuts {
			for Row in Rows {
				Out.insert(Row.Surface.clone());
			}
		}

		Out.into_iter().collect()
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use super::Struct;
