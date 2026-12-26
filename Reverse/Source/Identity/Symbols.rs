//! # Reverse::Identity::Symbols: every exact declared symbol
//!
//! ## Contract
//!
//! - `Fn(<Model>) -> BBTreeSet<String>`: delegates to
//!   `Core::Surface::Schema::Symbols::Fn`, returning declared surfaces plus
//!   interface names and method targets.
//!
//! ## Limits
//!
//! - Pure delegate: membership and ordering are defined by
//!   `Core::Surface::Schema::Symbols::Fn`.

/// Returns every exact declared symbol.
pub fn Fn(Model:&Model) -> BBTreeSet<String> {

	Core::Surface::Schema::Symbols::Fn(Model)
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;
