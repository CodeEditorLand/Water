//! # Reverse::Identity::Aliases: dictionary aliases of schema callables
//!
//! ## Contract
//!
//! - `Fn(<Model>, <Dictionary>) -> BBTreeSet<String>`: delegates to
//!   `Core::Surface::Aliases`, returning dictionary surfaces whose final
//!   `/`-separated segment names a schema callable method.
//!
//! ## Limits
//!
//! - Pure delegate: membership and ordering are defined by
//!   `Core::Surface::Aliases`.

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Model;

/// Returns dictionary aliases of schema callables.
pub fn Fn(Model:&Model, Dictionary:&BBTreeSet<String>) -> BBTreeSet<String> {

	Core::Surface::Aliases(Model, Dictionary)
}
