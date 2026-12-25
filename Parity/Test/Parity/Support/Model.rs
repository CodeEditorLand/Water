//! # Parity::Test::Parity::Support::Model: Model fixtures

//! ## Contract
//!
//! - Declares `Model`, `Write_Schema`, `Write_Dictionary`, `Write_Stubs`,
//!   `Fixture`, `SCHEMA_NAMES`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Model/Model.rs"]
pub mod Model;

#[path = "Model/Write_Schema.rs"]
pub mod Write_Schema;

#[path = "Model/Write_Dictionary.rs"]
pub mod Write_Dictionary;

#[path = "Model/Write_Stubs.rs"]
pub mod Write_Stubs;

#[path = "Model/Fixture.rs"]
pub mod Fixture;

#[path = "Model/SCHEMA_NAMES.rs"]
pub mod SCHEMA_NAMES;
