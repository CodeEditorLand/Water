//! # Emit::Test::Cocoon: Cocoon tests
//!
//! ## Contract
//!
//! - Declares `Output`, `Refuse`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Cocoon/Output.rs"]
pub mod Output;

#[path = "Cocoon/Refuse.rs"]
pub mod Refuse;
