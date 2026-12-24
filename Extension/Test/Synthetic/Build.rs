//! # LibraryExtension::Test::Synthetic::Build: Build tests

//! ## Contract
//!
//! - Declares `Build_Synthetic_Reads_Schema_JSON`, `Build_Refuses_Missing_Policy`, `Build_Derives_FuzzSkip_From_Policy_Data`, `Rest_Compiled_Base_Build_Still_Works`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Build_Synthetic_Reads_Schema_JSON;
pub mod Build_Refuses_Missing_Policy;
pub mod Build_Derives_FuzzSkip_From_Policy_Data;
pub mod Rest_Compiled_Base_Build_Still_Works;
