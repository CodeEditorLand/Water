//! # Reverse::Identity::Declared: declared surfaces
//!
//! ## Contract
//!
//! - `Fn(<Model>) -> BBTreeSet<String>`: delegates to
//!   `Core::Surface::Declared`, returning exact interface field names,
//!   interface method names and namespace method names.
//!
//! ## Limits
//!
//! - Pure delegate: membership and ordering are defined by
//!   `Core::Surface::Declared`.

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Model;

/// Returns declared schema surfaces.
pub fn Fn(Model:&Model) -> BBTreeSet<String> { Core::Surface::Declared(Model) }
