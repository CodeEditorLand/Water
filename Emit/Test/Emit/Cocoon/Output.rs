//! # Emit::Test::Cocoon::Output: Cocoon::Output tests
//!
//! ## Contract
//!
//! - Declares `Cocoon_Emits_MainContext_Table_And_Classification`, `Cocoon_Emits_Relay_When_Events_Missing`, `Cocoon_Manifest_Cleans_Stale_And_Keeps_Manual_Files`, `Cocoon_Output_Is_Deterministic_Across_Input_Order`, `Cocoon_Reads_RouteState_From_Target_Subdirectory`, `Fn_Emits_Cocoon_MainContext_When_Sibling_Exists`, `Fn_Refuses_Non_Product_Cocoon_Surface_Before_Writing`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Cocoon_Emits_MainContext_Table_And_Classification;
pub mod Cocoon_Emits_Relay_When_Events_Missing;
pub mod Cocoon_Manifest_Cleans_Stale_And_Keeps_Manual_Files;
pub mod Cocoon_Output_Is_Deterministic_Across_Input_Order;
pub mod Cocoon_Reads_RouteState_From_Target_Subdirectory;
pub mod Fn_Emits_Cocoon_MainContext_When_Sibling_Exists;
pub mod Fn_Refuses_Non_Product_Cocoon_Surface_Before_Writing;
