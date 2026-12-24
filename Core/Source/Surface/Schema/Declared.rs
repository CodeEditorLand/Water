//! # Core::Surface::Schema::Declared: declared surfaces
//!
//! ## Contract
//!
//! - `Fn(Model) -> BBTreeSet<Surface::Type>`: schema interface fields,
//!   interface methods and `Model.Methods` namespace methods, deduplicated and
//!   sorted.
//!
//! ## Limits
//!
//! - Empty names are skipped; no fuzzy matching.

/// Declared surfaces: schema interface fields, interface methods and
/// `Model.Methods` namespace methods, deduplicated and sorted.
pub fn Fn(Model:&Model) -> BBTreeSet<Surface::Type> {
	let mut Out:BBTreeSet<Surface::Type> = BBTreeSet::new();

	for Interface in Model.Interfaces.iter() {
		for Field in Interface.Fields.iter() {
			Insert::Fn(&mut Out, &Field.Name);
		}

		for Method in Interface.Methods.iter() {
			Insert::Fn(&mut Out, &Method.Name);
		}
	}

	for Method in Model.Methods.iter() {
		Insert::Fn(&mut Out, &Method.Name);
	}

	Out
}

use bbtree::unsync::BBTreeSet;
use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
use crate::Surface::Insert;
