//! # WaterReverse::Callable: schema callable surfaces
//!
//! ## What this is
//!
//! Delegates to `WaterCore::Surface::Callable`: interface methods and namespace
//! methods (interface fields are registry slots, not callable surfaces).
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use WaterSchema::Schema::Model;

pub fn Fn(Model:&Model) -> BTreeSet<String> {
	WaterCore::Surface::Callable(Model)
}
