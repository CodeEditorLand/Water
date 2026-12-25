//! # Policy::Test::Scenario::Scenario: Scenario tests

//! ## Contract
//!
//! - Declares `Collects_Suite_And_Test_Literals_With_Skip_And_Only`,
//!   `Refuses_Unparsable_Test_File`, `Missing_Test_Root_Is_Empty`,
//!   `Real_Editor_Scenarios_Are_Sorted_And_Spanned`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Scenario/Collects_Suite_And_Test_Literals_With_Skip_And_Only.rs"]
pub mod Collects_Suite_And_Test_Literals_With_Skip_And_Only;

#[path = "Scenario/Refuses_Unparsable_Test_File.rs"]
pub mod Refuses_Unparsable_Test_File;

#[path = "Scenario/Missing_Test_Root_Is_Empty.rs"]
pub mod Missing_Test_Root_Is_Empty;

#[path = "Scenario/Real_Editor_Scenarios_Are_Sorted_And_Spanned.rs"]
pub mod Real_Editor_Scenarios_Are_Sorted_And_Spanned;
