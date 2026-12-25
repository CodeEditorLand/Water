//! # Flow::Test::Flow::Selfcheck: Selfcheck tests

//! ## Contract
//!
//! - Declares `Selfcheck_Passes_When_Gates_And_Policy_Hold`,
//!   `Selfcheck_Fails_When_Policy_Is_Missing`,
//!   `Selfcheck_Fails_When_RouteState_Is_Missing`,
//!   `Selfcheck_Fails_And_Still_Writes_Report_When_Inputs_Are_Missing`,
//!   `Selfcheck_Fails_Naming_When_Emitted_Identifier_Is_Invented`; each child
//!   owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Selfcheck/Selfcheck_Passes_When_Gates_And_Policy_Hold.rs"]
pub mod Selfcheck_Passes_When_Gates_And_Policy_Hold;

#[path = "Selfcheck/Selfcheck_Fails_When_Policy_Is_Missing.rs"]
pub mod Selfcheck_Fails_When_Policy_Is_Missing;

#[path = "Selfcheck/Selfcheck_Fails_When_RouteState_Is_Missing.rs"]
pub mod Selfcheck_Fails_When_RouteState_Is_Missing;

#[path = "Selfcheck/Selfcheck_Fails_And_Still_Writes_Report_When_Inputs_Are_Missing.rs"]
pub mod Selfcheck_Fails_And_Still_Writes_Report_When_Inputs_Are_Missing;

#[path = "Selfcheck/Selfcheck_Fails_Naming_When_Emitted_Identifier_Is_Invented.rs"]
pub mod Selfcheck_Fails_Naming_When_Emitted_Identifier_Is_Invented;
