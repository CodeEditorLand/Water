//! # Reverse::Identity::Gate: naming gate
//!
//! ## Contract
//!
//! - `Fn(<Surfaces>, <Model>, <Dictionary>) -> Result<(), String>`: delegates
//!   to `Core::Surface::Name::Gate_All::Fn`; every emitted identifier must be
//!   an exact schema symbol or dictionary surface and a valid Rust identifier.
//! - Refuses violations (mechanism: `Result` listing every violation).
//!
//! ## Limits
//!
//! - Pure delegate: the identifier rules and violation list are defined by
//!   `Core::Surface::Name::Gate_All::Fn`.

/// Checks emitted identifiers against the naming gate.
///
/// # Errors
///
/// Returns an `Err` listing every violation from
/// `Core::Surface::Name::Gate_All::Fn`.
pub fn Fn(
	Surfaces:&BBTreeSet<String>,

	Model:&Model,

	Dictionary:&BBTreeSet<String>,
) -> Result<(), String> {

	Core::Surface::Name::Gate_All::Fn(Surfaces, Model, Dictionary)
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;
