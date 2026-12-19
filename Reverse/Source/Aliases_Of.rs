//! # WaterReverse::Aliases_Of: dictionary aliases of schema callables
//!
//! ## What this is
//!
//! Delegates to `WaterCore::Surface::Aliases`: dictionary surfaces whose final
//! `/`-separated segment names a schema callable method.
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use WaterSchema::Schema::Model;

pub fn Fn(Model:&Model, Dictionary:&BTreeSet<String>) -> BTreeSet<String> {
	WaterCore::Surface::Aliases(Model, Dictionary)
}
