//! # Reverse::Identity::Symbols: every exact declared symbol
//!
//! ## What this is
//!
//! Delegates to `Core::Surface::Symbols`: declared surfaces plus
//! interface names and method targets.
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use Schema::Schema::Model;

pub fn Fn(Model:&Model) -> BTreeSet<String> { Core::Surface::Symbols(Model) }
