//! # Emit::Test::Emit::Product: Emit::Product tests
//!
//! ## Contract
//!
//! - Declares `Fn_Emits_ProductTile_State_For_Default_Rows`,
//!   `Fn_Excludes_Non_Product_Rows_Before_Writing`,
//!   `Fn_Excludes_PolicySkipped_Unobservable_And_DriverCandidate_Rows`,
//!   `Fn_Passes_Product_Boundary_With_All_ProductTile_Fixture`,
//!   `Fn_Reads_RouteState_From_Target_Subdirectory`,
//!   `Write_Element_Excludes_Non_Product_Surface_Before_Writing`; each child
//!   owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Product/Fn_Emits_ProductTile_State_For_Default_Rows.rs"]
pub mod Fn_Emits_ProductTile_State_For_Default_Rows;

#[path = "Product/Fn_Excludes_Non_Product_Rows_Before_Writing.rs"]
pub mod Fn_Excludes_Non_Product_Rows_Before_Writing;

#[path = "Product/Fn_Excludes_PolicySkipped_Unobservable_And_DriverCandidate_Rows.rs"]
pub mod Fn_Excludes_PolicySkipped_Unobservable_And_DriverCandidate_Rows;

#[path = "Product/Fn_Passes_Product_Boundary_With_All_ProductTile_Fixture.rs"]
pub mod Fn_Passes_Product_Boundary_With_All_ProductTile_Fixture;

#[path = "Product/Fn_Reads_RouteState_From_Target_Subdirectory.rs"]
pub mod Fn_Reads_RouteState_From_Target_Subdirectory;

#[path = "Product/Write_Element_Excludes_Non_Product_Surface_Before_Writing.rs"]
pub mod Write_Element_Excludes_Non_Product_Surface_Before_Writing;
