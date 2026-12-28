//! # Emit::Test::Support::Text: Support::Text tests
//!
//! ## Contract
//!
//! - Declares `Checked_Artifacts`, `Generated`, `Named_Digest`, `Parse`,
//!   `Squash`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Text/Checked_Artifacts.rs"]
pub mod Checked_Artifacts;

#[path = "Text/Generated.rs"]
pub mod Generated;

#[path = "Text/Named_Digest.rs"]
pub mod Named_Digest;

#[path = "Text/Parse.rs"]
pub mod Parse;

#[path = "Text/Squash.rs"]
pub mod Squash;
