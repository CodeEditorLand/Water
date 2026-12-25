//! # Emit::Test::Emit::Tree: Emit::Tree tests
//!
//! ## Contract
//!
//! - Declares `Emit_Preserves_And_Indexes_Destination_Authored_Files`,
//!   `Fn_Emits_Override_Readme_Example_And_Row_Merge`,
//!   `Fn_Emits_Surfaces_Table_Contract_And_Per_Surface_Files`,
//!   `Fn_Generated_Tree_Compiles`,
//!   `Fn_Manifest_Cleans_Stale_And_Keeps_Manual_Files`,
//!   `Fn_Merges_Override_Rows_Into_Surfaces`, `Fn_Output_Is_Deterministic`,
//!   `emitted_tile_is_inlined_and_stable`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Tree/Emit_Preserves_And_Indexes_Destination_Authored_Files.rs"]
pub mod Emit_Preserves_And_Indexes_Destination_Authored_Files;

#[path = "Tree/Fn_Emits_Override_Readme_Example_And_Row_Merge.rs"]
pub mod Fn_Emits_Override_Readme_Example_And_Row_Merge;

#[path = "Tree/Fn_Emits_Surfaces_Table_Contract_And_Per_Surface_Files.rs"]
pub mod Fn_Emits_Surfaces_Table_Contract_And_Per_Surface_Files;

#[path = "Tree/Fn_Generated_Tree_Compiles.rs"]
pub mod Fn_Generated_Tree_Compiles;

#[path = "Tree/Fn_Manifest_Cleans_Stale_And_Keeps_Manual_Files.rs"]
pub mod Fn_Manifest_Cleans_Stale_And_Keeps_Manual_Files;

#[path = "Tree/Fn_Merges_Override_Rows_Into_Surfaces.rs"]
pub mod Fn_Merges_Override_Rows_Into_Surfaces;

#[path = "Tree/Fn_Output_Is_Deterministic.rs"]
pub mod Fn_Output_Is_Deterministic;

#[path = "Tree/emitted_tile_is_inlined_and_stable.rs"]
pub mod emitted_tile_is_inlined_and_stable;
