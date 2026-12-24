//! # Node::Build::Support::Tool: compiler, ccache and ninja probes
//!
//! ## Contract
//!
//! - Declares `Ccache_Available`, `Compiler` (CC/CXX with optional ccache
//!   prefix) and `Ninja_Available`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its probe.

pub(in crate::Build) mod Ccache_Available;

pub(in crate::Build) mod Compiler;

pub(in crate::Build) mod Ninja_Available;
