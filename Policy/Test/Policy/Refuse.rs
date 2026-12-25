//! # Policy::Test::Policy::Refuse: Refuse tests

//! ## Contract
//!
//! - Declares `RefusesMissingEditor`, `RefusesMissingSource`; each child owns
//!   its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Refuse/RefusesMissingEditor.rs"]
pub mod RefusesMissingEditor;

#[path = "Refuse/RefusesMissingSource.rs"]
pub mod RefusesMissingSource;
