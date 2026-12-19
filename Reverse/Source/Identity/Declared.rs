//! # Reverse::Identity::Declared: declared surfaces
//!
//! ## What this is
//!
//! Delegates to `Core::Surface::Declared`: exact interface field names,
//! interface method names and namespace method names.
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use Schema::Schema::Model;

pub fn Fn(Model:&Model) -> BTreeSet<String> { Core::Surface::Declared(Model) }
