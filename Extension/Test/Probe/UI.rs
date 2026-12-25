//! # LibraryExtension::Test::Probe::UI: UI tests

//! ## Contract
//!
//! - Declares `UI_Driver_Consumes_Copied_Scenarios_Bounded_And_Records_Steps`,
//!   `UI_Driver_Falls_Back_To_Fixed_Sequence_Without_Scenarios`; each child
//!   owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "UI/UI_Driver_Consumes_Copied_Scenarios_Bounded_And_Records_Steps.rs"]
pub mod UI_Driver_Consumes_Copied_Scenarios_Bounded_And_Records_Steps;

#[path = "UI/UI_Driver_Falls_Back_To_Fixed_Sequence_Without_Scenarios.rs"]
pub mod UI_Driver_Falls_Back_To_Fixed_Sequence_Without_Scenarios;
