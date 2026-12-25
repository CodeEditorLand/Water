//! # Emit::Test::Route: Route tests
//!
//! ## Contract
//!
//! - Declares `Fn_Emits_Route_Table_And_Module_Index`,
//!   `Fn_Omits_Route_Table_When_Routes_Absent`,
//!   `Fn_Refuses_Invalid_Product_Route_Before_Writing`,
//!   `Fn_Refuses_Route_Section_Without_Product_Rows`,
//!   `Fn_Route_Table_Is_Deterministic_Across_Order_And_Evidence`,
//!   `Read_Refuses_Malformed_Route_Section`,
//!   `Summary_Reverse_Artifacts_Derive_From_Reverse_Output`; each child owns
//!   its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Route/Fn_Emits_Route_Table_And_Module_Index.rs"]
pub mod Fn_Emits_Route_Table_And_Module_Index;

#[path = "Route/Fn_Omits_Route_Table_When_Routes_Absent.rs"]
pub mod Fn_Omits_Route_Table_When_Routes_Absent;

#[path = "Route/Fn_Refuses_Invalid_Product_Route_Before_Writing.rs"]
pub mod Fn_Refuses_Invalid_Product_Route_Before_Writing;

#[path = "Route/Fn_Refuses_Route_Section_Without_Product_Rows.rs"]
pub mod Fn_Refuses_Route_Section_Without_Product_Rows;

#[path = "Route/Fn_Route_Table_Is_Deterministic_Across_Order_And_Evidence.rs"]
pub mod Fn_Route_Table_Is_Deterministic_Across_Order_And_Evidence;

#[path = "Route/Read_Refuses_Malformed_Route_Section.rs"]
pub mod Read_Refuses_Malformed_Route_Section;

#[path = "Route/Summary_Reverse_Artifacts_Derive_From_Reverse_Output.rs"]
pub mod Summary_Reverse_Artifacts_Derive_From_Reverse_Output;
