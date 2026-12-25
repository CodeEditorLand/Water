//! # Harness::Test::Harness::ExtHost: ExtHost tests

//! ## Contract
//!
//! - Declares `ExtHost_Disables_Stub_Vsda_But_Keeps_Real_Module`,
//!   `ExtHost_Frame_Encodes_Control_Header_And_Body`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "ExtHost/ExtHost_Disables_Stub_Vsda_But_Keeps_Real_Module.rs"]
pub mod ExtHost_Disables_Stub_Vsda_But_Keeps_Real_Module;

#[path = "ExtHost/ExtHost_Frame_Encodes_Control_Header_And_Body.rs"]
pub mod ExtHost_Frame_Encodes_Control_Header_And_Body;
