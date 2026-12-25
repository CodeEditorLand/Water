//! # Harness::Test::Harness::Paths: Paths tests

//! ## Contract
//!
//! - Declares `Home_Points_At_The_Water_Harness_Rest_And_Land_Probe`,
//!   `Probe_Resolve_Prefers_Given_Then_Water_Dir_Then_Land_Fallback`,
//!   `Probe_Resolve_Returns_Absolute_Path_For_Relative_Water_Dir`,
//!   `Probe_Candidates_Include_Land_Target_Debug_Probe`,
//!   `Synthetic_Is_Noop_Without_Schema_And_Refuses_Missing_Dictionary`,
//!   `Environment_Directory_Is_Under_Water_Dir`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Paths/Home_Points_At_The_Water_Harness_Rest_And_Land_Probe.rs"]
pub mod Home_Points_At_The_Water_Harness_Rest_And_Land_Probe;

#[path = "Paths/Probe_Resolve_Prefers_Given_Then_Water_Dir_Then_Land_Fallback.rs"]
pub mod Probe_Resolve_Prefers_Given_Then_Water_Dir_Then_Land_Fallback;

#[path = "Paths/Probe_Resolve_Returns_Absolute_Path_For_Relative_Water_Dir.rs"]
pub mod Probe_Resolve_Returns_Absolute_Path_For_Relative_Water_Dir;

#[path = "Paths/Probe_Candidates_Include_Land_Target_Debug_Probe.rs"]
pub mod Probe_Candidates_Include_Land_Target_Debug_Probe;

#[path = "Paths/Synthetic_Is_Noop_Without_Schema_And_Refuses_Missing_Dictionary.rs"]
pub mod Synthetic_Is_Noop_Without_Schema_And_Refuses_Missing_Dictionary;

#[path = "Paths/Environment_Directory_Is_Under_Water_Dir.rs"]
pub mod Environment_Directory_Is_Under_Water_Dir;
