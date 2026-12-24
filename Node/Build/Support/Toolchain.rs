//! # Node::Build::Support::Toolchain: configure/make/ninja build helpers
//!
//! ## Contract
//!
//! - Declares `Build` (configure and build into a prefix), `Canonical`
//!   (canonicalise or keep a path) and `Ensure` (create a directory).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

#[path = "Toolchain/Build.rs"]
pub(in crate::Build) mod Build;

#[path = "Toolchain/Canonical.rs"]
pub(in crate::Build) mod Canonical;

#[path = "Toolchain/Ensure.rs"]
pub(in crate::Build) mod Ensure;
