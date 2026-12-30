//! # Reverse::Identity::Union: declared union for normalization
//!
//! ## Contract
//!
//! - `Fn(<Model>, <Dictionary>) -> BBTreeSet<String>`: delegates to
//!   `Core::Surface::Union::Union_Declared::Fn`, returning exact schema
//!   declared names unioned with exact dictionary surfaces, excluding
//!   dictionary aliases of schema callable methods.
//!
//! ## Limits
//!
//! - Pure delegate: membership and ordering are defined by
//!   `Core::Surface::Union::Union_Declared::Fn`.

/// Returns the declared union for normalization.
pub fn Fn(Model:&Model, Dictionary:&BBTreeSet<String>) -> BBTreeSet<String> {

	Core::Surface::Union::Union_Declared::Fn(Model, Dictionary)
}

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Shape::Model::Struct as Model;
