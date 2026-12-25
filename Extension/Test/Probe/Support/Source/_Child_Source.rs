//! # LibraryExtension::Test::Probe::Support::Source::_Child_Source: _Child_Source

//! ## Contract
//!
//! - Leaf `Support::Source::_Child_Source` of `LibraryExtension::Test::Probe`;
//!   the parent router contract applies.

/// Tracks the child source so cargo rebuilds when it changes.
pub const Const:&str = include_str!("../../Child/Child.ts");
