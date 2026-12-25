//! # ResearchKeys::Test::Keys::Refuse: Refuse tests

//! ## Contract
//!
//! - Declares `Refuses_Missing_Ledger`, `Refuses_Malformed_Ledger`; each child
//!   owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Refuse/Refuses_Missing_Ledger.rs"]
pub mod Refuses_Missing_Ledger;

#[path = "Refuse/Refuses_Malformed_Ledger.rs"]
pub mod Refuses_Malformed_Ledger;
