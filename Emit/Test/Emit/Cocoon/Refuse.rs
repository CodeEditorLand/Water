//! # Emit::Test::Cocoon::Refuse: Cocoon::Refuse tests
//!
//! ## Contract
//!
//! - Declares `Cocoon_Refuses_Malformed_Policy_And_Events`,
//!   `Cocoon_Refuses_Malformed_Protocol_And_RouteState`,
//!   `Cocoon_Refuses_Non_Product_And_Missing_Inputs`; each child owns its test
//!   or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Refuse/Cocoon_Refuses_Malformed_Policy_And_Events.rs"]
pub mod Cocoon_Refuses_Malformed_Policy_And_Events;

#[path = "Refuse/Cocoon_Refuses_Malformed_Protocol_And_RouteState.rs"]
pub mod Cocoon_Refuses_Malformed_Protocol_And_RouteState;

#[path = "Refuse/Cocoon_Refuses_Non_Product_And_Missing_Inputs.rs"]
pub mod Cocoon_Refuses_Non_Product_And_Missing_Inputs;
