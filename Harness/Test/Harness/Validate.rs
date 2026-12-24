//! # Harness::Test::Harness::Validate: Validate tests

//! ## Contract
//!
//! - Declares `Port_Zero_Is_Refused_Before_Editor`, `Missing_Editor_Is_Refused`, `Editor_Without_Package_JSON_Is_Refused`, `Editor_Without_Source_Is_Refused`, `WaterDir_That_Is_A_File_Is_Refused`, `Port_Validation_Accepts_Non_Zero`, `Editor_Validation_Accepts_A_Tree`, `WaterDir_Validation_Refuses_Empty_Path`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Port_Zero_Is_Refused_Before_Editor;
pub mod Missing_Editor_Is_Refused;
pub mod Editor_Without_Package_JSON_Is_Refused;
pub mod Editor_Without_Source_Is_Refused;
pub mod WaterDir_That_Is_A_File_Is_Refused;
pub mod Port_Validation_Accepts_Non_Zero;
pub mod Editor_Validation_Accepts_A_Tree;
pub mod WaterDir_Validation_Refuses_Empty_Path;
