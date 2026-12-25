//! # Flow::Test::RouteState::RouteSection: RouteSection tests

//! ## Contract
//!
//! - Declares `RouteState_Maps_Policy_Route_Section_To_States`,
//!   `RouteState_Route_Section_Full_Coverage_Counts`,
//!   `RouteState_Route_Section_Preserves_Surface_ProductTile`,
//!   `Real_Target_Keeps_Surface_ProductTile_402_And_Route_Counts`; each child
//!   owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "RouteSection/RouteState_Maps_Policy_Route_Section_To_States.rs"]
pub mod RouteState_Maps_Policy_Route_Section_To_States;

#[path = "RouteSection/RouteState_Route_Section_Full_Coverage_Counts.rs"]
pub mod RouteState_Route_Section_Full_Coverage_Counts;

#[path = "RouteSection/RouteState_Route_Section_Preserves_Surface_ProductTile.rs"]
pub mod RouteState_Route_Section_Preserves_Surface_ProductTile;

#[path = "RouteSection/Real_Target_Keeps_Surface_ProductTile_402_And_Route_Counts.rs"]
pub mod Real_Target_Keeps_Surface_ProductTile_402_And_Route_Counts;
