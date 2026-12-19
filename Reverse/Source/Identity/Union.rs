//! # Reverse::Identity::Union: declared union for normalization
//!
//! ## What this is
//!
//! Delegates to `Core::Surface::Union_Declared`: exact schema declared
//! names union exact dictionary surfaces, excluding aliases.
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use Schema::Schema::Model;

pub fn Fn(Model:&Model, Dictionary:&BTreeSet<String>) -> BTreeSet<String> {
	Core::Surface::Union_Declared(Model, Dictionary)
}
