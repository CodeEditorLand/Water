//! # Core::Surface::Schema::Symbols: every exact schema name
//!
//! ## Contract
//!
//! - `Fn(Model) -> BBTreeSet<Surface::Type>`: every exact name declared in the
//!   schema: the declared surfaces plus interface names and method targets.
//!
//! ## Limits
//!
//! - Delegates to `Declared::Fn`; no fuzzy matching.

use bbtree::unsync::BBTreeSet;
use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
use crate::Surface::Insert;

/// Every exact name declared in the schema: the declared surfaces plus
/// interface names and method targets.
pub fn Fn(Model:&Model) -> BBTreeSet<Surface::Type> {
	let mut Out = super::Declared::Fn(Model);

	for Interface in Model.Interfaces.iter() {
		Insert::Fn(&mut Out, &Interface.Name);

		for Method in Interface.Methods.iter() {
			for Target in Method.Target.iter() {
				Insert::Fn(&mut Out, Target);
			}
		}
	}

	for Method in Model.Methods.iter() {
		for Target in Method.Target.iter() {
			Insert::Fn(&mut Out, Target);
		}
	}

	Out
}
