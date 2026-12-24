//! # Flow::Test::RouteState::Inputs: Inputs tests

//! ## Contract
//!
//! - Declares `Optional_Inputs_Are_Accepted`, `Resolves_Target_Subdirectory`, `Missing_Coverage_Is_Refused`, `Malformed_Unobservable_Is_Refused`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Optional_Inputs_Are_Accepted;
pub mod Resolves_Target_Subdirectory;
pub mod Missing_Coverage_Is_Refused;
pub mod Malformed_Unobservable_Is_Refused;
