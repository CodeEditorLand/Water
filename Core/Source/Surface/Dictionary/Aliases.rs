//! # Core::Surface::Dictionary::Aliases: dictionary callable aliases
//!
//! ## Contract
//!
//! - `Fn(Model, Dictionary) -> BBTreeSet<Surface::Type>`: dictionary surfaces
//!   that alias a schema callable method: a dictionary surface with a `/` whose
//!   final `/`-separated segment names a schema callable method is the same
//!   surface as that method.
//!
//! ## Limits
//!
//! - Matches the final `/` segment only; no other normalization.

/// Dictionary surfaces that alias a schema callable method: a dictionary
/// surface with a `/` whose final `/`-separated segment names a schema
/// callable method is the same surface as that method.
pub fn Fn(
	Model:&Model,

	Dictionary:&BBTreeSet<Surface::Type>,
) -> BBTreeSet<Surface::Type> {

	let Callables = crate::Surface::Schema::Callable::Fn(Model);

	Dictionary
		.iter()
		.filter(|Name| {
			match Name.rsplit_once('/') {
				Some((_, Last)) => Callables.contains(Last),

				None => false,
			}
		})
		.cloned()
		.collect()
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
