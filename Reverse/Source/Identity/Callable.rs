//! # Reverse::Identity::Callable: schema callable surfaces
//!
//! ## Contract
//!
//! - `Fn(<Model>) -> BBTreeSet<String>`: delegates to
//!   `Core::Surface::Schema::Callable::Fn`, returning interface methods and
//!   namespace methods (interface fields are registry slots, not callable
//!   surfaces).
//!
//! ## Limits
//!
//! - Pure delegate: membership and ordering are defined by
//!   `Core::Surface::Schema::Callable::Fn`.

/// Returns schema callable surfaces.
pub fn Fn(Model:&Model) -> BBTreeSet<String> {

	Core::Surface::Schema::Callable::Fn(Model)
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;
