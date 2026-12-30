//! # Core::Surface::Schema::API: exported API functions
//!
//! ## Contract
//!
//! - `Fn(Model) -> BBTreeSet<Surface::Type>`: exported `Model.API` functions
//!   keyed `Namespace.Name` (callables outside the language-feature ledger).
//!
//! ## Limits
//!
//! - Entries with an empty namespace or name are skipped.

/// Exported `Model.API` functions keyed `Namespace.Name` (callables outside
/// the language-feature ledger).
pub fn Fn(Model:&Model) -> BBTreeSet<Surface::Type> {

	let mut Out:BBTreeSet<Surface::Type> = BBTreeSet::new();

	for Item in Model.API.iter() {
		if Item.Namespace.is_empty() || Item.Name.is_empty() {
			continue;
		}

		Out.insert(format!("{}.{}", Item.Namespace, Item.Name));
	}

	Out
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
