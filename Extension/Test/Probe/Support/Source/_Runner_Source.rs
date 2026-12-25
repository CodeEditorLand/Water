//! # LibraryExtension::Test::Probe::Support::Source::_Runner_Source: _Runner_Source

//! ## Contract
//!
//! - Leaf `Support::Source::_Runner_Source` of `LibraryExtension::Test::Probe`;
//!   the parent router contract applies.

/// Tracks the runner source so cargo rebuilds when it changes.
pub const Const:&str = include_str!("../../Runner/Runner.ts");
