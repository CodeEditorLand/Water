//! # Reverse::Identity::Declared: declared surfaces
//!
//! ## Contract
//!
//! - `Fn(<Model>) -> BBTreeSet<String>`: delegates to
//!   `Core::Surface::Schema::Declared::Fn`, returning exact interface field
//!   names, interface method names and namespace method names.
//!
//! ## Limits
//!
//! - Pure delegate: membership and ordering are defined by
//!   `Core::Surface::Schema::Declared::Fn`.

/// Returns declared schema surfaces.
pub fn Fn(Model:&Model) -> BBTreeSet<String> {

	Core::Surface::Schema::Declared::Fn(Model)
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;
