//! # Water::Test::Assembly::Seep: Seep tests

//! ## Contract
//!
//! - Declares `Seep_Refuses_Surface_To_Capability`,
//!   `Seep_Accepts_Surface_To_Boundary`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Seep/Seep_Refuses_Surface_To_Capability.rs"]
pub mod Seep_Refuses_Surface_To_Capability;

#[path = "Seep/Seep_Accepts_Surface_To_Boundary.rs"]
pub mod Seep_Accepts_Surface_To_Boundary;
