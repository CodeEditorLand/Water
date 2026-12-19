//! # WaterReverse::Gate: naming gate
//!
//! ## What this is
//!
//! Delegates to `WaterCore::Surface::Gate_All`: every emitted identifier must
//! be an exact schema symbol or dictionary surface and a valid Rust identifier.
//!
//! ## What it refuses
//!
//! - Violations: `Err` listing every violation.

use std::collections::BTreeSet;

use WaterSchema::Schema::Model;

pub fn Fn(
	Surfaces:&BTreeSet<String>,

	Model:&Model,

	Dictionary:&BTreeSet<String>,
) -> Result<(), String> {
	WaterCore::Surface::Gate_All(Surfaces, Model, Dictionary)
}
