//! # Coverage::Test::Coverage::Support::Model: Model fixtures

//! ## Contract
//!
//! - Declares `Model`, `Write_Schema`, `Write_Dictionary`, `Write_Map`; each
//!   child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Model/Model.rs"]
pub mod Model;

#[path = "Model/Write_Schema.rs"]
pub mod Write_Schema;

#[path = "Model/Write_Dictionary.rs"]
pub mod Write_Dictionary;

#[path = "Model/Write_Map.rs"]
pub mod Write_Map;
