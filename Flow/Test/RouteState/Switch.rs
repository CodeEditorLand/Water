//! # Flow::Test::RouteState::Switch: Switch tests

//! ## Contract
//!
//! - Declares `Promote_Allows_Valid_Chain`, `Promote_Refuses_DriverCandidate_To_ProductTile`, `Promote_Refuses_ProductTile_Without_Corroboration_Or_Gate`, `Demote_Returns_Rows_To_Gap_And_Refuses_Gap`, `Only_ProductTile_Emits_Product`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Promote_Allows_Valid_Chain;
pub mod Promote_Refuses_DriverCandidate_To_ProductTile;
pub mod Promote_Refuses_ProductTile_Without_Corroboration_Or_Gate;
pub mod Demote_Returns_Rows_To_Gap_And_Refuses_Gap;
pub mod Only_ProductTile_Emits_Product;
