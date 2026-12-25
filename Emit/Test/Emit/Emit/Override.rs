//! # Emit::Test::Emit::Override: Emit::Override tests
//!
//! ## Contract
//!
//! - Declares `Fn_Override_Precedence_Wins_Over_Shortcuts`,
//!   `Fn_Promotes_Shortcuts_To_Native_And_Emits_Native_Table`,
//!   `Fn_Removed_Shortcuts_Revert_Rows_To_Passthrough`,
//!   `Override_Root_Falls_Back_To_Sibling`; each child owns its test or
//!   fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Override/Fn_Override_Precedence_Wins_Over_Shortcuts.rs"]
pub mod Fn_Override_Precedence_Wins_Over_Shortcuts;

#[path = "Override/Fn_Promotes_Shortcuts_To_Native_And_Emits_Native_Table.rs"]
pub mod Fn_Promotes_Shortcuts_To_Native_And_Emits_Native_Table;

#[path = "Override/Fn_Removed_Shortcuts_Revert_Rows_To_Passthrough.rs"]
pub mod Fn_Removed_Shortcuts_Revert_Rows_To_Passthrough;

#[path = "Override/Override_Root_Falls_Back_To_Sibling.rs"]
pub mod Override_Root_Falls_Back_To_Sibling;
