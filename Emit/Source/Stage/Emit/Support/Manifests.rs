//! # Emit::Emit::Support::Manifests: emitted-manifest helpers
//!
//! ## Contract
//!
//! - Declares `Manifest`, `Manifest_Text`, `Previous_Manifest` and
//!   `Safe_Relative`; each child owns one manifest concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod Manifest;

pub(in super::super) mod Manifest_Text;

pub(in super::super) mod Previous_Manifest;

pub(in super::super) mod Safe_Relative;
