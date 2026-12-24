//! # Emit::Test::SurfaceTree: SurfaceTree tests
//!
//! ## Contract
//!
//! - Declares `Fn_Emits_No_Shared_Surface_Tree`, `Tree_Contract_Declares_Element_Trees`, `Write_Element_Emits_Typed_Surface_Tree_From_SurfaceTable`, `Write_Element_Emits_Typed_Tables_From_Water_Ledgers`, `Write_Element_Refuses_Malformed_Surface_Table`, `Write_Element_Refuses_Malformed_Typed_Tables`, `Write_Element_Removes_Stale_Typed_Tables_When_Source_Removed`, `Write_Element_Retains_Alias_Rows_By_Exact_Product_Id`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Fn_Emits_No_Shared_Surface_Tree;
pub mod Tree_Contract_Declares_Element_Trees;
pub mod Write_Element_Emits_Typed_Surface_Tree_From_SurfaceTable;
pub mod Write_Element_Emits_Typed_Tables_From_Water_Ledgers;
pub mod Write_Element_Refuses_Malformed_Surface_Table;
pub mod Write_Element_Refuses_Malformed_Typed_Tables;
pub mod Write_Element_Removes_Stale_Typed_Tables_When_Source_Removed;
pub mod Write_Element_Retains_Alias_Rows_By_Exact_Product_Id;
