//! # Coverage::Coverage::Port::Normalize: exact declared-surface normalization
//!
//! ## Contract
//!
//! - `Fn(Port:&str, Declared:&BBTreeSet<String>) -> Option<String>`: normalizes
//!   one observed `Port` 1:1 to an exact declared surface: the whole port when
//!   it is declared, otherwise its final `/`-separated segment when that is
//!   declared. Returns `None` otherwise (unmatched).
//!
//! ## Limits
//!
//! - Delegates to `Core::Surface::Name::Normalize::Fn`.

/// Normalizes one observed `Port` 1:1 to an exact declared surface: the whole
/// port when it is declared, otherwise its final `/`-separated segment when
/// that is declared. Returns `None` otherwise (unmatched).
pub fn Fn(Port:&str, Declared:&BBTreeSet<String>) -> Option<String> {

	Core::Surface::Name::Normalize::Fn(Port, Declared)
}

use bbtree::unsync::BBTreeSet;
