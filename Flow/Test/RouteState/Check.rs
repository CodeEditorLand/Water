//! # Flow::Test::RouteState::Check::Fn: Check tests

//! ## Contract
//!
//! - Declares `Check_Refuses_ProductTile_Without_Evidence`,
//!   `Check_Refuses_DriverCandidate_To_ProductTile_Jump`,
//!   `Check_Rejects_Invalid_Independence`,
//!   `Check_Refuses_Corroboration_Violations`,
//!   `Check_Refuses_Invalid_Route_Section`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Check/Check_Refuses_ProductTile_Without_Evidence.rs"]
pub mod Check_Refuses_ProductTile_Without_Evidence;

#[path = "Check/Check_Refuses_DriverCandidate_To_ProductTile_Jump.rs"]
pub mod Check_Refuses_DriverCandidate_To_ProductTile_Jump;

#[path = "Check/Check_Rejects_Invalid_Independence.rs"]
pub mod Check_Rejects_Invalid_Independence;

#[path = "Check/Check_Refuses_Corroboration_Violations.rs"]
pub mod Check_Refuses_Corroboration_Violations;

#[path = "Check/Check_Refuses_Invalid_Route_Section.rs"]
pub mod Check_Refuses_Invalid_Route_Section;
