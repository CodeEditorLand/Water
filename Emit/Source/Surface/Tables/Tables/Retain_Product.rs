//! # Emit::Tables::Tables::Retain_Product: retain product rows
//!
//! ## Contract
//!
//! - Leaf `Tables::Retain_Product` of `Emit::Tables`; the parent router
//!   contract applies.

impl Struct {

	/// Retains only policy and shortcut rows whose surface is in `Product`.
	pub fn Retain_Product(&mut self, Product:&BBTreeSet<String>) {
		if let Some(Rows) = &mut self.Policy {
			Rows.retain(|Row| Product.contains(&Row.Surface));
		}

		if let Some(Rows) = &mut self.Shortcuts {
			Rows.retain(|Row| Product.contains(&Row.Surface));
		}
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use super::Struct;
