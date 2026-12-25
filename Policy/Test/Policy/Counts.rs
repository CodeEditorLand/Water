//! # Policy::Test::Policy::Counts: Counts tests

//! ## Contract
//!
//! - Declares `CountsMatchPolicy`, `ExactClassifications`; each child owns its
//!   test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Counts/CountsMatchPolicy.rs"]
pub mod CountsMatchPolicy;

#[path = "Counts/ExactClassifications.rs"]
pub mod ExactClassifications;
