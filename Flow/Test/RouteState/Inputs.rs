//! # Flow::Test::RouteState::Inputs: Inputs tests

//! ## Contract
//!
//! - Declares `Optional_Inputs_Are_Accepted`, `Resolves_Target_Subdirectory`,
//!   `Missing_Coverage_Is_Refused`, `Malformed_Unobservable_Is_Refused`; each
//!   child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Inputs/Optional_Inputs_Are_Accepted.rs"]
pub mod Optional_Inputs_Are_Accepted;

#[path = "Inputs/Resolves_Target_Subdirectory.rs"]
pub mod Resolves_Target_Subdirectory;

#[path = "Inputs/Missing_Coverage_Is_Refused.rs"]
pub mod Missing_Coverage_Is_Refused;

#[path = "Inputs/Malformed_Unobservable_Is_Refused.rs"]
pub mod Malformed_Unobservable_Is_Refused;
