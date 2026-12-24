//! # Node::Test::Build::Build: Build tests

//! ## Contract
//!
//! - Declares `Build_Refuses_Checkout_Without_Configure`, `Build_Refuses_Missing_Patch_On_Configure_Fixture`, `Build_Failure_Resets_Checkout_And_Cleans_Untracked_File`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Build_Refuses_Checkout_Without_Configure;
pub mod Build_Refuses_Missing_Patch_On_Configure_Fixture;
pub mod Build_Failure_Resets_Checkout_And_Cleans_Untracked_File;
