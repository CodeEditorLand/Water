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

pub(in crate::Build) mod Git;

pub(in crate::Build) mod Tool;

pub(in crate::Build) mod Toolchain;
