//! # Reverse::Test::Reverse::Support::Fixture: Fixture fixtures

//! ## Contract
//!
//! - Declares `Model`, `Write_Schema`, `Write_Dictionary`, `Write_Map`, `Row`,
//!   `Write_Events_Root`, `Write_Events_Harness`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Fixture/Model.rs"]
pub mod Model;

#[path = "Fixture/Write_Schema.rs"]
pub mod Write_Schema;

#[path = "Fixture/Write_Dictionary.rs"]
pub mod Write_Dictionary;

#[path = "Fixture/Write_Map.rs"]
pub mod Write_Map;

#[path = "Fixture/Row.rs"]
pub mod Row;

#[path = "Fixture/Write_Events_Root.rs"]
pub mod Write_Events_Root;

#[path = "Fixture/Write_Events_Harness.rs"]
pub mod Write_Events_Harness;
