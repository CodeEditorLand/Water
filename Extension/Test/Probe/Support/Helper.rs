//! # LibraryExtension::Test::Probe::Support::Helper: Helper fixtures

//! ## Contract
//!
//! - Declares `Matching`, `Stack`, `Build_UI_Extension`, `Run_UI_Runner`; each
//!   child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Helper/Matching.rs"]
pub mod Matching;

#[path = "Helper/Stack.rs"]
pub mod Stack;

#[path = "Helper/Build_UI_Extension.rs"]
pub mod Build_UI_Extension;

#[path = "Helper/Run_UI_Runner.rs"]
pub mod Run_UI_Runner;
