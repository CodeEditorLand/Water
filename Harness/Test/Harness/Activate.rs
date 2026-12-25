//! # Harness::Test::Harness::Activate: Activate tests

//! ## Contract
//!
//! - Declares `Activate_Frame_RPC_And_Parse_Round_Trip`,
//!   `Activate_Config_Data_Has_Empty_Models_And_Scopes`,
//!   `Activate_Init_Data_Carries_Synthetic_Extension_And_Activation`,
//!   `Activate_Init_Data_Is_Empty_Without_Synthetic_Extension`,
//!   `Activate_File_URI_Emits_Forward_Slash_URI_Components`,
//!   `Activate_Extension_Description_Refuses_Missing_Manifest`; each child owns
//!   its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Activate/Activate_Frame_RPC_And_Parse_Round_Trip.rs"]
pub mod Activate_Frame_RPC_And_Parse_Round_Trip;

#[path = "Activate/Activate_Config_Data_Has_Empty_Models_And_Scopes.rs"]
pub mod Activate_Config_Data_Has_Empty_Models_And_Scopes;

#[path = "Activate/Activate_Init_Data_Carries_Synthetic_Extension_And_Activation.rs"]
pub mod Activate_Init_Data_Carries_Synthetic_Extension_And_Activation;

#[path = "Activate/Activate_Init_Data_Is_Empty_Without_Synthetic_Extension.rs"]
pub mod Activate_Init_Data_Is_Empty_Without_Synthetic_Extension;

#[path = "Activate/Activate_File_URI_Emits_Forward_Slash_URI_Components.rs"]
pub mod Activate_File_URI_Emits_Forward_Slash_URI_Components;

#[path = "Activate/Activate_Extension_Description_Refuses_Missing_Manifest.rs"]
pub mod Activate_Extension_Description_Refuses_Missing_Manifest;
