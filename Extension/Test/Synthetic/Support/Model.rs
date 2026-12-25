//! # LibraryExtension::Test::Synthetic::Support::Model: Model fixtures

//! ## Contract
//!
//! - Declares `Real_Or_Fixture_Model`, `Fixture_Model`, `Fixture_Schema_Model`,
//!   `Expected_Methods`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Model/Real_Or_Fixture_Model.rs"]
pub mod Real_Or_Fixture_Model;

#[path = "Model/Fixture_Model.rs"]
pub mod Fixture_Model;

#[path = "Model/Fixture_Schema_Model.rs"]
pub mod Fixture_Schema_Model;

#[path = "Model/Expected_Methods.rs"]
pub mod Expected_Methods;
