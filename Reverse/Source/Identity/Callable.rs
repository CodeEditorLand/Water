//! # Reverse::Identity::Callable: schema callable surfaces
//!
//! ## Contract
//!
//! - `Fn(<Model>) -> BBTreeSet<String>`: delegates to
//!   `Core::Surface::Callable`, returning interface methods and namespace
//!   methods (interface fields are registry slots, not callable surfaces).
//!
//! ## Limits
//!
//! - Pure delegate: membership and ordering are defined by
//!   `Core::Surface::Callable`.

use bbtree::unsync::BBTreeSet;

use Schema::Schema::Model;

/// Returns schema callable surfaces.
pub fn Fn(Model:&Model) -> BBTreeSet<String> { Core::Surface::Callable(Model) }
