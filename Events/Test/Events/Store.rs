//! # Events::Test::Events::Store: Store tests

//! ## Contract
//!
//! - Declares `Append_Read_Cursor_Count_And_Export`,
//!   `Deterministic_Export_Across_Reopen`,
//!   `Reopen_Keeps_Session_Events_Cursor_And_Appends_Next_Seq`,
//!   `Torn_Tail_Line_Is_Ignored_On_Reopen`,
//!   `Append_Unknown_Session_Is_Refused`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Store/Append_Read_Cursor_Count_And_Export.rs"]
pub mod Append_Read_Cursor_Count_And_Export;

#[path = "Store/Deterministic_Export_Across_Reopen.rs"]
pub mod Deterministic_Export_Across_Reopen;

#[path = "Store/Reopen_Keeps_Session_Events_Cursor_And_Appends_Next_Seq.rs"]
pub mod Reopen_Keeps_Session_Events_Cursor_And_Appends_Next_Seq;

#[path = "Store/Torn_Tail_Line_Is_Ignored_On_Reopen.rs"]
pub mod Torn_Tail_Line_Is_Ignored_On_Reopen;

#[path = "Store/Append_Unknown_Session_Is_Refused.rs"]
pub mod Append_Unknown_Session_Is_Refused;
