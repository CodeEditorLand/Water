//! # Reverse::Identity::Symbols: every exact declared symbol
//!
//! ## Contract
//!
//! - `Fn(<Model>) -> BTreeSet<String>`: delegates to `Core::Surface::Symbols`,
//!   returning declared surfaces plus interface names and method targets.
//!
//! ## Limits
//!
//! - Pure delegate: membership and ordering are defined by
//!   `Core::Surface::Symbols`.

use std::collections::BTreeSet;

use Schema::Schema::Model;

/// Returns every exact declared symbol.
pub fn Fn(Model:&Model) -> BTreeSet<String> { Core::Surface::Symbols(Model) }
