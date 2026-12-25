//! # Node::Test::Build::Patch: Patch tests

//! ## Contract
//!
//! - Declares `Patch_Declares_Surveyor_Realm_And_Probe_Entry`,
//!   `Patch_Applies_To_Scratch_Copy_And_Clean_Removes_Surveyor`; each child
//!   owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Patch/Patch_Declares_Surveyor_Realm_And_Probe_Entry.rs"]
pub mod Patch_Declares_Surveyor_Realm_And_Probe_Entry;

#[path = "Patch/Patch_Applies_To_Scratch_Copy_And_Clean_Removes_Surveyor.rs"]
pub mod Patch_Applies_To_Scratch_Copy_And_Clean_Removes_Surveyor;
