//! # Flow::Test::RouteRecord::RouteRecord: RouteRecord tests

//! ## Contract
//!
//! - Declares `Routes_Enumerates_All_Named_Combinations_Profiles_Overlays`,
//!   `Routes_Is_Deterministic`, `Routes_Resolves_Target_Subdirectory`; each
//!   child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "RouteRecord/Routes_Enumerates_All_Named_Combinations_Profiles_Overlays.rs"]
pub mod Routes_Enumerates_All_Named_Combinations_Profiles_Overlays;

#[path = "RouteRecord/Routes_Is_Deterministic.rs"]
pub mod Routes_Is_Deterministic;

#[path = "RouteRecord/Routes_Resolves_Target_Subdirectory.rs"]
pub mod Routes_Resolves_Target_Subdirectory;
