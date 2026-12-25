//! # LibraryExtension::Test::Probe::Support::Compiled::Probe_JS: Probe_JS

//! ## Contract
//!
//! - Leaf `Support::Compiled::Probe_JS` of `LibraryExtension::Test::Probe`; the
//!   parent router contract applies.

/// Compiled probe bootstrap (Rest, build time).
pub const Const:&str = Compile::Probe!("../Addon/Probe.ts");
