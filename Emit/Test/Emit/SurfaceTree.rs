//! # Emit::Test::SurfaceTree: SurfaceTree tests
//!
//! ## Contract
//!
//! - Declares `Fn_Emits_No_Shared_Surface_Tree`,
//!   `Tree_Contract_Declares_Element_Trees`,
//!   `Write_Element_Emits_Typed_Surface_Tree_From_SurfaceTable`,
//!   `Write_Element_Emits_Typed_Tables_From_Water_Ledgers`,
//!   `Write_Element_Refuses_Malformed_Surface_Table`,
//!   `Write_Element_Refuses_Malformed_Typed_Tables`,
//!   `Write_Element_Removes_Stale_Typed_Tables_When_Source_Removed`,
//!   `Write_Element_Retains_Alias_Rows_By_Exact_Product_ID`; each child owns
//!   its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "SurfaceTree/Fn_Emits_No_Shared_Surface_Tree.rs"]
pub mod Fn_Emits_No_Shared_Surface_Tree;

#[path = "SurfaceTree/Tree_Contract_Declares_Element_Trees.rs"]
pub mod Tree_Contract_Declares_Element_Trees;

#[path = "SurfaceTree/Write_Element_Emits_Typed_Surface_Tree_From_SurfaceTable.rs"]
pub mod Write_Element_Emits_Typed_Surface_Tree_From_SurfaceTable;

#[path = "SurfaceTree/Write_Element_Emits_Typed_Tables_From_Water_Ledgers.rs"]
pub mod Write_Element_Emits_Typed_Tables_From_Water_Ledgers;

#[path = "SurfaceTree/Write_Element_Refuses_Malformed_Surface_Table.rs"]
pub mod Write_Element_Refuses_Malformed_Surface_Table;

#[path = "SurfaceTree/Write_Element_Refuses_Malformed_Typed_Tables.rs"]
pub mod Write_Element_Refuses_Malformed_Typed_Tables;

#[path = "SurfaceTree/Write_Element_Removes_Stale_Typed_Tables_When_Source_Removed.rs"]
pub mod Write_Element_Removes_Stale_Typed_Tables_When_Source_Removed;

#[path = "SurfaceTree/Write_Element_Retains_Alias_Rows_By_Exact_Product_ID.rs"]
pub mod Write_Element_Retains_Alias_Rows_By_Exact_Product_ID;
