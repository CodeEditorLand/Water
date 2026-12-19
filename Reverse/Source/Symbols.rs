//! # WaterReverse::Symbols: every exact declared symbol
//!
//! ## What this is
//!
//! Delegates to `WaterCore::Surface::Symbols`: declared surfaces plus
//! interface names and method targets.
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use WaterSchema::Schema::Model;

pub fn Fn(Model:&Model) -> BTreeSet<String> {
	WaterCore::Surface::Symbols(Model)
}
