//! # Flow::Test::RouteState::Check::Fn: Check tests

//! ## Contract
//!
//! - Declares `Check_Refuses_ProductTile_Without_Evidence`, `Check_Refuses_DriverCandidate_To_ProductTile_Jump`, `Check_Rejects_Invalid_Independence`, `Check_Refuses_Corroboration_Violations`, `Check_Refuses_Invalid_Route_Section`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Check_Refuses_ProductTile_Without_Evidence;
pub mod Check_Refuses_DriverCandidate_To_ProductTile_Jump;
pub mod Check_Rejects_Invalid_Independence;
pub mod Check_Refuses_Corroboration_Violations;
pub mod Check_Refuses_Invalid_Route_Section;
