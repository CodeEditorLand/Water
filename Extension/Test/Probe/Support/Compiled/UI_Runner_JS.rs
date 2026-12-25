//! # LibraryExtension::Test::Probe::Support::Compiled::UI_Runner_JS: UI_Runner_JS

//! ## Contract
//!
//! - Leaf `Support::Compiled::UI_Runner_JS` of `LibraryExtension::Test::Probe`;
//!   the parent router contract applies.

/// Compiled UI driver runner (Rest, build time).
pub const Const:&str = Compile::Probe!("Test/UI/Runner/Runner.ts");
