//! # LibraryExtension::Test::Probe::Support::Source::_Preload_Source: _Preload_Source

//! ## Contract
//!
//! - Leaf `Support::Source::_Preload_Source` of
//!   `LibraryExtension::Test::Probe`; the parent router contract applies.

/// Tracks the preload source so cargo rebuilds when it changes.
pub const Const:&str = include_str!("../../Preload/Preload.ts");
