//! # Core::Surface::Name::Gate_All: naming gate for identifier sets
//!
//! ## Contract
//!
//! - `Fn(Surfaces, Model, Dictionary) -> Result<(), String>`: naming gate for a
//!   set of emitted identifiers. Returns `Err` listing every violation.
//!
//! ## Limits
//!
//! - Reports every violating surface in one error; no early exit.

/// Naming gate for a set of emitted identifiers. Returns `Err` listing every
/// violation.
pub fn Fn(
	Surfaces:&BBTreeSet<Surface::Type>,

	Model:&Model,

	Dictionary:&BBTreeSet<Surface::Type>,
) -> Result<(), String> {

	let Symbols = crate::Surface::Schema::Symbols::Fn(Model);

	let mut Violations:Vec<String> = Vec::new();

	for Surface in Surfaces.iter() {
		if !Symbols.contains(Surface) && !Dictionary.contains(Surface) {
			Violations.push(format!(
				"identifier `{Surface}` is not a declared surface"
			));
		} else if !super::Ident_Valid::Fn(Surface) {
			Violations.push(format!(
				"identifier `{Surface}` is not a valid Rust identifier"
			));
		}
	}

	if Violations.is_empty() {
		Ok(())
	} else {
		Err(format!("Naming gate refused: {}", Violations.join("; ")))
	}
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Surface::Identity::Surface;
