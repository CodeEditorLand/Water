//! # Emit::Test::Support: Support tests
//!
//! ## Contract
//!
//! - Declares `Fixture`, `Text`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Support/Fixture.rs"]
pub mod Fixture;

#[path = "Support/Text.rs"]
pub mod Text;
