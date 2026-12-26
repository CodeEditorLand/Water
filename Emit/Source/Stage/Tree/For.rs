//! # Emit::Tree::For: look up one tree contract
//!
//! ## Contract
//!
//! - `Fn(Element:&str) -> Option<&'static Contract::Struct>`: looks up one
//!   Element's tree contract by name.
//!
//! ## Limits
//!
//! - Exact Element-name match only.

/// Looks up one Element's tree contract by name.
pub fn Fn(Element:&str) -> Option<&'static Contract::Struct> {

	super::Rows::Fn().iter().find(|Row| Row.Element == Element)
}

use super::Contract;
