//! # Emit::Test::Emit::Override: Emit::Override tests
//!
//! ## Contract
//!
//! - Declares `Fn_Override_Precedence_Wins_Over_Shortcuts`, `Fn_Promotes_Shortcuts_To_Native_And_Emits_Native_Table`, `Fn_Removed_Shortcuts_Revert_Rows_To_Passthrough`, `Override_Root_Falls_Back_To_Sibling`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Fn_Override_Precedence_Wins_Over_Shortcuts;
pub mod Fn_Promotes_Shortcuts_To_Native_And_Emits_Native_Table;
pub mod Fn_Removed_Shortcuts_Revert_Rows_To_Passthrough;
pub mod Override_Root_Falls_Back_To_Sibling;
