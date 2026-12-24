//! # Emit::Emit::Support: private helper category router
//!
//! ## Contract
//!
//! - Declares the private helper categories `Manifests`, `Overrides` and `Rows`
//!   used by `Emit::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its helpers.

pub(super) mod Manifests;

pub(super) mod Overrides;

pub(super) mod Rows;
