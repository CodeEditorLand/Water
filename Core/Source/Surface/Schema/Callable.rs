//! # Core::Surface::Schema::Callable: schema callable methods
//!
//! ## Contract
//!
//! - `Fn(Model) -> BBTreeSet<Surface::Type>`: schema callable methods:
//!   interface methods and namespace methods. Interface fields are registry
//!   slots, not callable surfaces.
//!
//! ## Limits
//!
//! - Empty names are skipped; no fuzzy matching.

use bbtree::unsync::BBTreeSet;
use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
use crate::Surface::Insert;

/// Schema callable methods: interface methods and namespace methods.
/// Interface fields are registry slots, not callable surfaces.
pub fn Fn(Model:&Model) -> BBTreeSet<Surface::Type> {
	let mut Out:BBTreeSet<Surface::Type> = BBTreeSet::new();

	for Interface in Model.Interfaces.iter() {
		for Method in Interface.Methods.iter() {
			Insert::Fn(&mut Out, &Method.Name);
		}
	}

	for Method in Model.Methods.iter() {
		Insert::Fn(&mut Out, &Method.Name);
	}

	Out
}
