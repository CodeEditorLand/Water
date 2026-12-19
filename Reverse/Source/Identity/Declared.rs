//! # Reverse::Identity::Declared: declared surfaces
//!
//! ## Contract
//!
//! - `Fn(<Model>) -> BTreeSet<String>`: delegates to `Core::Surface::Declared`,
//!   returning exact interface field names, interface method names and
//!   namespace method names.
//!
//! ## Limits
//!
//! - Pure delegate: membership and ordering are defined by
//!   `Core::Surface::Declared`.

use std::collections::BTreeSet;

use Schema::Schema::Model;

/// Returns declared schema surfaces.
pub fn Fn(Model:&Model) -> BTreeSet<String> { Core::Surface::Declared(Model) }
