//! # Water::Test::Assembly::Wafer: Wafer tests

//! ## Contract
//!
//! - Declares `Wafer_Transitions_Follow_State_Machine`, `Clone_On_Reentry_Creates_Child_Wafer_And_Refuses_Over_Depth`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Wafer_Transitions_Follow_State_Machine;
pub mod Clone_On_Reentry_Creates_Child_Wafer_And_Refuses_Over_Depth;
