//! # LibraryExtension::Test::Probe::Support::Compiled::UI_VSCode_JS: UI_VSCode_JS

//! ## Contract
//!
//! - Leaf `Support::Compiled::UI_VSCode_JS` of `LibraryExtension::Test::Probe`;
//!   the parent router contract applies.

/// Compiled vscode stub for the UI driver test (Rest, build time).
pub const Const:&str = Compile::Probe!("Test/UI/VSCode/VSCode.ts");
