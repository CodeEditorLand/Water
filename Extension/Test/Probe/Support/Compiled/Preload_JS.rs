//! # LibraryExtension::Test::Probe::Support::Compiled::Preload_JS: Preload_JS

//! ## Contract
//!
//! - Leaf `Support::Compiled::Preload_JS` of `LibraryExtension::Test::Probe`;
//!   the parent router contract applies.

/// Compiled child preload (Rest, build time).
pub const Const:&str = Compile::Probe!("Test/Probe/Preload/Preload.ts");
