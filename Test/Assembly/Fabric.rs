//! # Water::Test::Assembly::Fabric: Fabric tests

//! ## Contract
//!
//! - Declares `Weave_Enumeration_Accepts_Legal_And_Refuses_Unknown_Tech`,
//!   `Strand_Enumerates_Paths`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Fabric/Weave_Enumeration_Accepts_Legal_And_Refuses_Unknown_Tech.rs"]
pub mod Weave_Enumeration_Accepts_Legal_And_Refuses_Unknown_Tech;

#[path = "Fabric/Strand_Enumerates_Paths.rs"]
pub mod Strand_Enumerates_Paths;
