//! # Harness::Test::Harness::Activate: Activate tests

//! ## Contract
//!
//! - Declares `Activate_Frame_Rpc_And_Parse_Round_Trip`, `Activate_Config_Data_Has_Empty_Models_And_Scopes`, `Activate_Init_Data_Carries_Synthetic_Extension_And_Activation`, `Activate_Init_Data_Is_Empty_Without_Synthetic_Extension`, `Activate_File_Uri_Emits_Forward_Slash_Uri_Components`, `Activate_Extension_Description_Refuses_Missing_Manifest`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Activate_Frame_Rpc_And_Parse_Round_Trip;
pub mod Activate_Config_Data_Has_Empty_Models_And_Scopes;
pub mod Activate_Init_Data_Carries_Synthetic_Extension_And_Activation;
pub mod Activate_Init_Data_Is_Empty_Without_Synthetic_Extension;
pub mod Activate_File_Uri_Emits_Forward_Slash_Uri_Components;
pub mod Activate_Extension_Description_Refuses_Missing_Manifest;
