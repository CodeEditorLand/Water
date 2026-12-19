//! # Reverse::Identity::Callable: schema callable surfaces
//!
//! ## What this is
//!
//! Delegates to `Core::Surface::Callable`: interface methods and namespace
//! methods (interface fields are registry slots, not callable surfaces).
//!
//! ## What it refuses
//!
//! - Nothing: pure delegate.

use std::collections::BTreeSet;

use Schema::Schema::Model;

pub fn Fn(Model:&Model) -> BTreeSet<String> { Core::Surface::Callable(Model) }
