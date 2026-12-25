//! # LibraryExtension::Test::Synthetic::Build: Build tests

//! ## Contract
//!
//! - Declares `Build_Synthetic_Reads_Schema_JSON`,
//!   `Build_Refuses_Missing_Policy`, `Build_Derives_FuzzSkip_From_Policy_Data`,
//!   `Rest_Compiled_Base_Build_Still_Works`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Build/Build_Synthetic_Reads_Schema_JSON.rs"]
pub mod Build_Synthetic_Reads_Schema_JSON;

#[path = "Build/Build_Refuses_Missing_Policy.rs"]
pub mod Build_Refuses_Missing_Policy;

#[path = "Build/Build_Derives_FuzzSkip_From_Policy_Data.rs"]
pub mod Build_Derives_FuzzSkip_From_Policy_Data;

#[path = "Build/Rest_Compiled_Base_Build_Still_Works.rs"]
pub mod Rest_Compiled_Base_Build_Still_Works;
