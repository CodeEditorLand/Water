//! # Reverse::Identity::Aliases: dictionary aliases of schema callables
//!
//! ## What this is
//!
//! Delegates to `Core::Surface::Aliases`: dictionary surfaces whose final
//! `/`-separated segment names a schema callable method.
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use Schema::Schema::Model;

pub fn Fn(Model:&Model, Dictionary:&BTreeSet<String>) -> BTreeSet<String> {
	Core::Surface::Aliases(Model, Dictionary)
}
