//! # WaterReverse::Declared: declared surfaces
//!
//! ## What this is
//!
//! Delegates to `WaterCore::Surface::Declared`: exact interface field names,
//! interface method names and namespace method names.
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use WaterSchema::Schema::Model;

pub fn Fn(Model:&Model) -> BTreeSet<String> {
	WaterCore::Surface::Declared(Model)
}
