//! # Node::Test::Build::Native: Native tests

//! ## Contract
//!
//! - Declares `Native_Patch_Declares_Libuv_Hooks_And_Separated_Sections`,
//!   `Native_Patch_Applies_To_Scratch_Copy`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Native/Native_Patch_Declares_Libuv_Hooks_And_Separated_Sections.rs"]
pub mod Native_Patch_Declares_Libuv_Hooks_And_Separated_Sections;

#[path = "Native/Native_Patch_Applies_To_Scratch_Copy.rs"]
pub mod Native_Patch_Applies_To_Scratch_Copy;
