//! # LibraryExtension::Test::Probe::Support::Compiled::Runner_JS: Runner_JS

//! ## Contract
//!
//! - Leaf `Support::Compiled::Runner_JS` of `LibraryExtension::Test::Probe`;
//!   the parent router contract applies.

/// Compiled Node runner (Rest, build time).
pub const Const:&str = Compile::Probe!("Test/Probe/Runner/Runner.ts");
