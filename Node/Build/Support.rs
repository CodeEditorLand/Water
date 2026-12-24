//! # Node::Build::Support: private build helpers
//!
//! ## Contract
//!
//! - Declares `Git` (patch apply, reset and tracked-file check), `Toolchain`
//!   (configure/make/ninja build and path helpers) and `Tool` (compiler,
//!   ccache and ninja probes).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

#[path = "Support/Git.rs"]
pub(in crate::Build) mod Git;

#[path = "Support/Tool.rs"]
pub(in crate::Build) mod Tool;

#[path = "Support/Toolchain.rs"]
pub(in crate::Build) mod Toolchain;
