//! # LibraryExtension::Test::Probe::Support::Source::_UI_Runner_Source: _UI_Runner_Source

//! ## Contract
//!
//! - Leaf `Support::Source::_UI_Runner_Source` of
//!   `LibraryExtension::Test::Probe`; the parent router contract applies.

/// Tracks the UI runner source so cargo rebuilds when it changes.
pub const Const:&str = include_str!("../../../UI/Runner/Runner.ts");
