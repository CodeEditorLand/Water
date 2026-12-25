//! # Flow::Test::RouteState::State: State tests

//! ## Contract
//!
//! - Declares `RouteState_Maps_Partition_To_States`,
//!   `RouteState_Is_Deterministic`,
//!   `RouteState_Preserves_Promoted_ProductTile_On_Rerun`,
//!   `RouteState_Refuses_Promoted_ProductTile_When_Corroboration_Lost`; each
//!   child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "State/RouteState_Maps_Partition_To_States.rs"]
pub mod RouteState_Maps_Partition_To_States;

#[path = "State/RouteState_Is_Deterministic.rs"]
pub mod RouteState_Is_Deterministic;

#[path = "State/RouteState_Preserves_Promoted_ProductTile_On_Rerun.rs"]
pub mod RouteState_Preserves_Promoted_ProductTile_On_Rerun;

#[path = "State/RouteState_Refuses_Promoted_ProductTile_When_Corroboration_Lost.rs"]
pub mod RouteState_Refuses_Promoted_ProductTile_When_Corroboration_Lost;
