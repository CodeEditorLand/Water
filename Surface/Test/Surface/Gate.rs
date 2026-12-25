//! # Surface::Test::Surface::Gate: Gate tests

//! ## Contract
//!
//! - Declares `Gate_Refuses_Invented_Name`,
//!   `Protocol_Gate_Requires_Exact_Methods`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Gate/Gate_Refuses_Invented_Name.rs"]
pub mod Gate_Refuses_Invented_Name;

#[path = "Gate/Protocol_Gate_Requires_Exact_Methods.rs"]
pub mod Protocol_Gate_Requires_Exact_Methods;
