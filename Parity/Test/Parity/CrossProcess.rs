//! # Parity::Test::Parity::CrossProcess: CrossProcess tests

//! ## Contract
//!
//! - Declares `CrossProcess_Receipt_Records_Flows_Pids_Kinds_And_Targets`, `CrossProcess_Receipt_Merges_CDP_Targets_Flows_And_Digest`, `CrossProcess_CDP_Port_Falls_Back_To_CDP_JSON`, `CrossProcess_CDP_Rows_Already_In_Events_Are_Not_Double_Counted`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod CrossProcess_Receipt_Records_Flows_Pids_Kinds_And_Targets;
pub mod CrossProcess_Receipt_Merges_CDP_Targets_Flows_And_Digest;
pub mod CrossProcess_CDP_Port_Falls_Back_To_CDP_JSON;
pub mod CrossProcess_CDP_Rows_Already_In_Events_Are_Not_Double_Counted;
