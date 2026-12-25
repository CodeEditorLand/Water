//! # Emit::Test::Support::Text: Support::Text tests
//!
//! ## Contract
//!
//! - Declares `Digest_Of`, `Named_Digest`, `Parse`, `Squash`; each child owns
//!   its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Text/Digest_Of.rs"]
pub mod Digest_Of;

#[path = "Text/Named_Digest.rs"]
pub mod Named_Digest;

#[path = "Text/Parse.rs"]
pub mod Parse;

#[path = "Text/Squash.rs"]
pub mod Squash;
