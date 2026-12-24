//! # Policy::Test::Policy::Refuse: Refuse tests

//! ## Contract
//!
//! - Declares `RefusesMissingEditor`, `RefusesMissingSource`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod RefusesMissingEditor;
pub mod RefusesMissingSource;
