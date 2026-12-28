//! # Reverse::Identity::Normalize: exact 1:1 port normalization
//!
//! ## Contract
//!
//! - `Fn(<Port>, <Symbols>) -> Option<String>`: delegates to
//!   `Core::Surface::Name::Normalize::Fn`, returning the whole port when
//!   declared, otherwise its final `/`-separated segment when declared.
//! - Refuses a gap row with `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Pure delegate: matching rules are defined by
//!   `Core::Surface::Name::Normalize::Fn`.

/// Normalizes a port to an exact declared surface, when one matches.
pub fn Fn(Port:&str, Symbols:&BBTreeSet<String>) -> Option<String> {

	Core::Surface::Name::Normalize::Fn(Port, Symbols)
}

use bbtree::unsync::BBTreeSet;
