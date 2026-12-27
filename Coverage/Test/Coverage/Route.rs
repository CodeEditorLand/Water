//! # Coverage::Test::Coverage::Route: Route tests

//! ## Contract
//!
//! - Declares `Unobservable_Rows_Classify_And_Leave_Route_Gap`,
//!   `Refuses_Malformed_Unobservable_Rows`,
//!   `Refuses_Empty_Unobservable_Witness`, `Policy_Missing_Fails_Route_Check`,
//!   `Policy_Complete_Passes_Route_Check`,
//!   `Control_Port_Is_Partitioned_Out_Of_Gap`,
//!   `Route_Partition_Is_Exclusive_Across_Observed_Policy_And_Unobservable`,
//!   `Refuses_Malformed_Policy_Surfaces`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Route/Unobservable_Rows_Classify_And_Leave_Route_Gap.rs"]
pub mod Unobservable_Rows_Classify_And_Leave_Route_Gap;

#[path = "Route/Refuses_Malformed_Unobservable_Rows.rs"]
pub mod Refuses_Malformed_Unobservable_Rows;

#[path = "Route/Refuses_Empty_Unobservable_Witness.rs"]
pub mod Refuses_Empty_Unobservable_Witness;

#[path = "Route/Policy_Missing_Fails_Route_Check.rs"]
pub mod Policy_Missing_Fails_Route_Check;

#[path = "Route/Policy_Complete_Passes_Route_Check.rs"]
pub mod Policy_Complete_Passes_Route_Check;

#[path = "Route/Control_Port_Is_Partitioned_Out_Of_Gap.rs"]
pub mod Control_Port_Is_Partitioned_Out_Of_Gap;

#[path = "Route/Route_Partition_Is_Exclusive_Across_Observed_Policy_And_Unobservable.rs"]
pub mod Route_Partition_Is_Exclusive_Across_Observed_Policy_And_Unobservable;

#[path = "Route/Refuses_Malformed_Policy_Surfaces.rs"]
pub mod Refuses_Malformed_Policy_Surfaces;
