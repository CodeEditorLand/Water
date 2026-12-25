//! # Parity::Test::Oracle::Oracle: Oracle tests

//! ## Contract
//!
//! - Declares `Oracle_Writes_Deterministic_Metadata_Receipt`,
//!   `Oracle_Summarizes_Diagnostics_And_Optional_Digests`,
//!   `Oracle_Records_Bounded_Execution_Receipt`,
//!   `Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete`,
//!   `Oracle_Accepts_Complete_Full_Suite_Receipt`,
//!   `Oracle_Refuses_Malformed_Execution_Receipt`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Oracle/Oracle_Writes_Deterministic_Metadata_Receipt.rs"]
pub mod Oracle_Writes_Deterministic_Metadata_Receipt;

#[path = "Oracle/Oracle_Summarizes_Diagnostics_And_Optional_Digests.rs"]
pub mod Oracle_Summarizes_Diagnostics_And_Optional_Digests;

#[path = "Oracle/Oracle_Records_Bounded_Execution_Receipt.rs"]
pub mod Oracle_Records_Bounded_Execution_Receipt;

#[path = "Oracle/Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete.rs"]
pub mod Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete;

#[path = "Oracle/Oracle_Accepts_Complete_Full_Suite_Receipt.rs"]
pub mod Oracle_Accepts_Complete_Full_Suite_Receipt;

#[path = "Oracle/Oracle_Refuses_Malformed_Execution_Receipt.rs"]
pub mod Oracle_Refuses_Malformed_Execution_Receipt;
