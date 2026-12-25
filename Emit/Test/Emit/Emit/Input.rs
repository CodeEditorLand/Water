//! # Emit::Test::Emit::Input: Emit::Input tests
//!
//! ## Contract
//!
//! - Declares `Fn_Refuses_Invalid_RouteState_Before_Writing`,
//!   `Fn_Refuses_Malformed_Shortcuts_Before_Writing`,
//!   `Fn_Refuses_Missing_RouteState_Before_Writing`; each child owns its test
//!   or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Input/Fn_Refuses_Invalid_RouteState_Before_Writing.rs"]
pub mod Fn_Refuses_Invalid_RouteState_Before_Writing;

#[path = "Input/Fn_Refuses_Malformed_Shortcuts_Before_Writing.rs"]
pub mod Fn_Refuses_Malformed_Shortcuts_Before_Writing;

#[path = "Input/Fn_Refuses_Missing_RouteState_Before_Writing.rs"]
pub mod Fn_Refuses_Missing_RouteState_Before_Writing;
