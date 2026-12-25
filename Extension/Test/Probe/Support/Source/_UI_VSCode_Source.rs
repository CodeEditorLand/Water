//! # LibraryExtension::Test::Probe::Support::Source::_UI_VSCode_Source: _UI_VSCode_Source

//! ## Contract
//!
//! - Leaf `Support::Source::_UI_VSCode_Source` of
//!   `LibraryExtension::Test::Probe`; the parent router contract applies.

/// Tracks the UI vscode stub source so cargo rebuilds when it changes.
pub const Const:&str = include_str!("../../../UI/VSCode/VSCode.ts");
