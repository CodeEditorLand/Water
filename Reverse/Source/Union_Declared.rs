//! # WaterReverse::Union_Declared: declared union for normalization
//!
//! ## What this is
//!
//! Delegates to `WaterCore::Surface::Union_Declared`: exact schema declared
//! names union exact dictionary surfaces, excluding aliases.
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use WaterSchema::Schema::Model;

pub fn Fn(Model:&Model, Dictionary:&BTreeSet<String>) -> BTreeSet<String> {
	WaterCore::Surface::Union_Declared(Model, Dictionary)
}
