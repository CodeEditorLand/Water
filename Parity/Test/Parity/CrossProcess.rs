//! # Parity::Test::Parity::CrossProcess: CrossProcess tests

//! ## Contract
//!
//! - Declares `CrossProcess_Receipt_Records_Flows_Pids_Kinds_And_Targets`,
//!   `CrossProcess_Receipt_Merges_CDP_Targets_Flows_And_Digest`,
//!   `CrossProcess_CDP_Port_Falls_Back_To_CDP_JSON`,
//!   `CrossProcess_CDP_Rows_Already_In_Events_Are_Not_Double_Counted`; each
//!   child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "CrossProcess/CrossProcess_Receipt_Records_Flows_Pids_Kinds_And_Targets.rs"]
pub mod CrossProcess_Receipt_Records_Flows_Pids_Kinds_And_Targets;

#[path = "CrossProcess/CrossProcess_Receipt_Merges_CDP_Targets_Flows_And_Digest.rs"]
pub mod CrossProcess_Receipt_Merges_CDP_Targets_Flows_And_Digest;

#[path = "CrossProcess/CrossProcess_CDP_Port_Falls_Back_To_CDP_JSON.rs"]
pub mod CrossProcess_CDP_Port_Falls_Back_To_CDP_JSON;

#[path = "CrossProcess/CrossProcess_CDP_Rows_Already_In_Events_Are_Not_Double_Counted.rs"]
pub mod CrossProcess_CDP_Rows_Already_In_Events_Are_Not_Double_Counted;
