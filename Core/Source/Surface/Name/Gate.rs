//! # Core::Surface::Name::Gate: naming gate for one identifier
//!
//! ## Contract
//!
//! - `Fn(Name, Model, Dictionary) -> Result<(), String>`: naming gate for one
//!   emitted identifier: it must be an exact schema symbol or dictionary
//!   surface and a valid Rust identifier.
//!
//! ## Limits
//!
//! - Checks one name; `Gate_All::Fn` lists every violation for a set.

/// Naming gate for one emitted identifier: it must be an exact schema symbol
/// or dictionary surface and a valid Rust identifier.
pub fn Fn(
	Name:&str,

	Model:&Model,

	Dictionary:&BBTreeSet<Surface::Type>,
) -> Result<(), String> {

	let Symbols = crate::Surface::Schema::Symbols::Fn(Model);

	if !Symbols.contains(Name) && !Dictionary.contains(Name) {
		Err(format!("identifier `{Name}` is not a declared surface"))
	} else if !super::Ident_Valid::Fn(Name) {
		Err(format!("identifier `{Name}` is not a valid Rust identifier"))
	} else {
		Ok(())
	}
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
