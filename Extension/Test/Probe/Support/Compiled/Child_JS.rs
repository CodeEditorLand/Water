//! # LibraryExtension::Test::Probe::Support::Compiled::Child_JS: Child_JS

//! ## Contract
//!
//! - Leaf `Support::Compiled::Child_JS` of `LibraryExtension::Test::Probe`; the
//!   parent router contract applies.

/// Compiled child entry (Rest, build time).
pub const Const:&str = Compile::Probe!("Test/Probe/Child/Child.ts");
