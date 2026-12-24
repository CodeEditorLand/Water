//! # Emit::Test::Emit::Tree: Emit::Tree tests
//!
//! ## Contract
//!
//! - Declares `Emit_Preserves_And_Indexes_Destination_Authored_Files`, `Fn_Emits_Override_Readme_Example_And_Row_Merge`, `Fn_Emits_Surfaces_Table_Contract_And_Per_Surface_Files`, `Fn_Generated_Tree_Compiles`, `Fn_Manifest_Cleans_Stale_And_Keeps_Manual_Files`, `Fn_Merges_Override_Rows_Into_Surfaces`, `Fn_Output_Is_Deterministic`, `emitted_tile_is_inlined_and_stable`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Emit_Preserves_And_Indexes_Destination_Authored_Files;
pub mod Fn_Emits_Override_Readme_Example_And_Row_Merge;
pub mod Fn_Emits_Surfaces_Table_Contract_And_Per_Surface_Files;
pub mod Fn_Generated_Tree_Compiles;
pub mod Fn_Manifest_Cleans_Stale_And_Keeps_Manual_Files;
pub mod Fn_Merges_Override_Rows_Into_Surfaces;
pub mod Fn_Output_Is_Deterministic;
pub mod emitted_tile_is_inlined_and_stable;
