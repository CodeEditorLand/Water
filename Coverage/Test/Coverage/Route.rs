//! # Coverage::Test::Coverage::Route: Route tests

//! ## Contract
//!
//! - Declares `Unobservable_Rows_Classify_And_Leave_Route_Gap`, `Refuses_Malformed_Unobservable_Rows`, `Refuses_Empty_Unobservable_Witness`, `Policy_Missing_Fails_Route_Check`, `Policy_Complete_Passes_Route_Check`, `Control_Port_Is_Partitioned_Out_Of_Gap`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Unobservable_Rows_Classify_And_Leave_Route_Gap;
pub mod Refuses_Malformed_Unobservable_Rows;
pub mod Refuses_Empty_Unobservable_Witness;
pub mod Policy_Missing_Fails_Route_Check;
pub mod Policy_Complete_Passes_Route_Check;
pub mod Control_Port_Is_Partitioned_Out_Of_Gap;
