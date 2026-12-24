//! # Node::Build::Support::Git: git2 helpers for the Node checkout
//!
//! ## Contract
//!
//! - Declares `Apply` (apply the patch), `Reset` (forced checkout to HEAD)
//!   and `Tracked` (whether HEAD already tracks `lib/surveyor.js`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub(in crate::Build) mod Apply;

pub(in crate::Build) mod Reset;

pub(in crate::Build) mod Tracked;
