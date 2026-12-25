//! # Reverse::Test::Reverse::Events: Events tests

//! ## Contract
//!
//! - Declares `Harness_Events_Shape_And_Unmatched_Gap_Rows`,
//!   `Prefers_Harness_Events_Over_Root_Events`,
//!   `Deterministic_Output_Across_Runs`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Events/Harness_Events_Shape_And_Unmatched_Gap_Rows.rs"]
pub mod Harness_Events_Shape_And_Unmatched_Gap_Rows;

#[path = "Events/Prefers_Harness_Events_Over_Root_Events.rs"]
pub mod Prefers_Harness_Events_Over_Root_Events;

#[path = "Events/Deterministic_Output_Across_Runs.rs"]
pub mod Deterministic_Output_Across_Runs;
