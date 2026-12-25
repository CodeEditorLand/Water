//! # LibraryExtension::Test::Synthetic::Policy: Policy tests

//! ## Contract
//!
//! - Declares `Policy_Parse_Rejects_Malformed_Input`,
//!   `Strategy_Maps_Are_Policy_Derived_And_Selection_Is_Strategy_Aware`; each
//!   child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Policy/Policy_Parse_Rejects_Malformed_Input.rs"]
pub mod Policy_Parse_Rejects_Malformed_Input;

#[path = "Policy/Strategy_Maps_Are_Policy_Derived_And_Selection_Is_Strategy_Aware.rs"]
pub mod Strategy_Maps_Are_Policy_Derived_And_Selection_Is_Strategy_Aware;
