//! # Harness::Test::Harness::Events: Events tests

//! ## Contract
//!
//! - Declares `Events_Assemble_And_Flatten_Drain_Pairs`,
//!   `Events_Main_Target_Records_Switch_Row_Per_Target`,
//!   `Events_Record_Prepared_Synthetic`,
//!   `Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target`,
//!   `Events_Export_From_Store_Keeps_Events_JSON_Shape`,
//!   `Events_From_Store_Exports_Full_Ledger`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Events/Events_Assemble_And_Flatten_Drain_Pairs.rs"]
pub mod Events_Assemble_And_Flatten_Drain_Pairs;

#[path = "Events/Events_Main_Target_Records_Switch_Row_Per_Target.rs"]
pub mod Events_Main_Target_Records_Switch_Row_Per_Target;

#[path = "Events/Events_Record_Prepared_Synthetic.rs"]
pub mod Events_Record_Prepared_Synthetic;

#[path = "Events/Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target.rs"]
pub mod Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target;

#[path = "Events/Events_Export_From_Store_Keeps_Events_JSON_Shape.rs"]
pub mod Events_Export_From_Store_Keeps_Events_JSON_Shape;

#[path = "Events/Events_From_Store_Exports_Full_Ledger.rs"]
pub mod Events_From_Store_Exports_Full_Ledger;
