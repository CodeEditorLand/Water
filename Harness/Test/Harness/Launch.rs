//! # Harness::Test::Harness::Launch: Launch tests

//! ## Contract
//!
//! - Declares `Launch_Arguments_Carry_Inspector_Extensions_And_Server_Flags`,
//!   `Launch_Settings_Derive_Extensions_And_Data_Under_Server_And_Water_Dir`;
//!   each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Launch/Launch_Arguments_Carry_Inspector_Extensions_And_Server_Flags.rs"]
pub mod Launch_Arguments_Carry_Inspector_Extensions_And_Server_Flags;

#[path = "Launch/Launch_Settings_Derive_Extensions_And_Data_Under_Server_And_Water_Dir.rs"]
pub mod Launch_Settings_Derive_Extensions_And_Data_Under_Server_And_Water_Dir;
