//! # Emit::Emit::Support: private helper category router
//!
//! ## Contract
//!
//! - Declares the private helper categories `Overrides`, `Rows` and `State`
//!   used by `Emit::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its helpers.

pub(super) mod Overrides;

pub(super) mod Rows;

pub(super) mod State;
