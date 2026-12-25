//! # ResearchKeys::Test::Boundary::Refuse: Refuse tests

//! ## Contract
//!
//! - Declares `Refuses_Product_Research_Dependency`,
//!   `Refuses_Product_Keys_Artifact`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Refuse/Refuses_Product_Research_Dependency.rs"]
pub mod Refuses_Product_Research_Dependency;

#[path = "Refuse/Refuses_Product_Keys_Artifact.rs"]
pub mod Refuses_Product_Keys_Artifact;
