//! # LibraryExtension::Test::Probe::Support::Source::_Probe_Source: _Probe_Source

//! ## Contract
//!
//! - Leaf `Support::Source::_Probe_Source` of `LibraryExtension::Test::Probe`;
//!   the parent router contract applies.

/// Tracks the probe source so cargo rebuilds when it changes.
pub const Const:&str = include_str!("../../../../../Addon/Probe.ts");
