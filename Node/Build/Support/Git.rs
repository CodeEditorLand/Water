//! # Node::Build::Support::Git: git2 helpers for the Node checkout
//!
//! ## Contract
//!
//! - Declares `Apply` (apply the patch), `Reset` (forced checkout to HEAD) and
//!   `Tracked` (whether HEAD already tracks `lib/surveyor.js`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

#[path = "Git/Apply.rs"]
pub(in crate::Build) mod Apply;

#[path = "Git/Reset.rs"]
pub(in crate::Build) mod Reset;

#[path = "Git/Tracked.rs"]
pub(in crate::Build) mod Tracked;
