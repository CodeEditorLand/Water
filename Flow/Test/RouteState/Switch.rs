//! # Flow::Test::RouteState::Switch: Switch tests

//! ## Contract
//!
//! - Declares `Promote_Allows_Valid_Chain`,
//!   `Promote_Refuses_DriverCandidate_To_ProductTile`,
//!   `Promote_Refuses_ProductTile_Without_Corroboration_Or_Gate`,
//!   `Demote_Returns_Rows_To_Gap_And_Refuses_Gap`,
//!   `Only_ProductTile_Emits_Product`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Switch/Promote_Allows_Valid_Chain.rs"]
pub mod Promote_Allows_Valid_Chain;

#[path = "Switch/Promote_Refuses_DriverCandidate_To_ProductTile.rs"]
pub mod Promote_Refuses_DriverCandidate_To_ProductTile;

#[path = "Switch/Promote_Refuses_ProductTile_Without_Corroboration_Or_Gate.rs"]
pub mod Promote_Refuses_ProductTile_Without_Corroboration_Or_Gate;

#[path = "Switch/Demote_Returns_Rows_To_Gap_And_Refuses_Gap.rs"]
pub mod Demote_Returns_Rows_To_Gap_And_Refuses_Gap;

#[path = "Switch/Only_ProductTile_Emits_Product.rs"]
pub mod Only_ProductTile_Emits_Product;
