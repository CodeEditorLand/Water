//! # Harness::Test::Harness::Process: Process tests

//! ## Contract
//!
//! - Declares `Child_Stop_Kills_And_Reaps_Process`, `Child_Stop_Kills_Descendants_In_Process_Group`, `Live_Socket_Reader_Feeds_Durable_Store`, `Logs_Capture_Copies_ExtHost_And_Server_Logs_Into_Harness`, `Supervisor_Store_Open_Returns_Empty_Mark`, `Supervisor_Store_Open_Reports_Last_Mark_After_Append`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Child_Stop_Kills_And_Reaps_Process;
pub mod Child_Stop_Kills_Descendants_In_Process_Group;
pub mod Live_Socket_Reader_Feeds_Durable_Store;
pub mod Logs_Capture_Copies_ExtHost_And_Server_Logs_Into_Harness;
pub mod Supervisor_Store_Open_Returns_Empty_Mark;
pub mod Supervisor_Store_Open_Reports_Last_Mark_After_Append;
