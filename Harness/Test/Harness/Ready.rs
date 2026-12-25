//! # Harness::Test::Harness::Ready: Ready tests

//! ## Contract
//!
//! - Declares `Ready_Filter_Keeps_Node_Target_With_Debugger_Urls`,
//!   `Ready_Target_Fetches_And_Filters_JSON_List`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Ready/Ready_Filter_Keeps_Node_Target_With_Debugger_Urls.rs"]
pub mod Ready_Filter_Keeps_Node_Target_With_Debugger_Urls;

#[path = "Ready/Ready_Target_Fetches_And_Filters_JSON_List.rs"]
pub mod Ready_Target_Fetches_And_Filters_JSON_List;
