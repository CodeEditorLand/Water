//! # Events::Test::Events::Store: Store tests

//! ## Contract
//!
//! - Declares `Append_Read_Cursor_Count_And_Export`, `Deterministic_Export_Across_Reopen`, `Reopen_Keeps_Session_Events_Cursor_And_Appends_Next_Seq`, `Torn_Tail_Line_Is_Ignored_On_Reopen`, `Append_Unknown_Session_Is_Refused`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Append_Read_Cursor_Count_And_Export;
pub mod Deterministic_Export_Across_Reopen;
pub mod Reopen_Keeps_Session_Events_Cursor_And_Appends_Next_Seq;
pub mod Torn_Tail_Line_Is_Ignored_On_Reopen;
pub mod Append_Unknown_Session_Is_Refused;
