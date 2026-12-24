//! # Harness::Test::Harness::Events: Events tests

//! ## Contract
//!
//! - Declares `Events_Assemble_And_Flatten_Drain_Pairs`, `Events_Main_Target_Records_Switch_Row_Per_Target`, `Events_Record_Prepared_Synthetic`, `Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target`, `Events_Export_From_Store_Keeps_Events_JSON_Shape`, `Events_From_Store_Exports_Full_Ledger`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Events_Assemble_And_Flatten_Drain_Pairs;
pub mod Events_Main_Target_Records_Switch_Row_Per_Target;
pub mod Events_Record_Prepared_Synthetic;
pub mod Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target;
pub mod Events_Export_From_Store_Keeps_Events_JSON_Shape;
pub mod Events_From_Store_Exports_Full_Ledger;
