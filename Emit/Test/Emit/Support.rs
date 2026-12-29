//! # Emit::Test::Support: Support tests
//!
//! ## Contract
//!
//! - Declares `Cocoon`, `Fixture`, `Override`, `State`, `Text`; each child owns
//!   its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Support/Cocoon.rs"]
pub mod Cocoon;

#[path = "Support/Fixture.rs"]
pub mod Fixture;

#[path = "Support/Override.rs"]
pub mod Override;

#[path = "Support/State.rs"]
pub mod State;

#[path = "Support/Text.rs"]
pub mod Text;
