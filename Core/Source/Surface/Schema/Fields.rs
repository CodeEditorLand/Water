//! # Core::Surface::Schema::Fields: schema interface fields
//!
//! ## Contract
//!
//! - `Fn(Model) -> BBTreeSet<Surface::Type>`: schema interface fields
//!   (non-callable registry slots), deduplicated and sorted.
//!
//! ## Limits
//!
//! - Empty names are skipped; no fuzzy matching.

use bbtree::unsync::BBTreeSet;
use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
use crate::Surface::Insert;

/// Schema interface fields (non-callable registry slots).
pub fn Fn(Model:&Model) -> BBTreeSet<Surface::Type> {
	let mut Out:BBTreeSet<Surface::Type> = BBTreeSet::new();

	for Interface in Model.Interfaces.iter() {
		for Field in Interface.Fields.iter() {
			Insert::Fn(&mut Out, &Field.Name);
		}
	}

	Out
}
