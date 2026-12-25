//! # Schema::Test::Fixture::Fixture: Fixture tests

//! ## Contract
//!
//! - Declares `Round_Trip_Real_Model`, `Golden_Output_Deterministic`,
//!   `Filtered_Variant_Drops_Field`, `Refuses_Malformed_Model`; each child owns
//!   its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Fixture/Round_Trip_Real_Model.rs"]
pub mod Round_Trip_Real_Model;

#[path = "Fixture/Golden_Output_Deterministic.rs"]
pub mod Golden_Output_Deterministic;

#[path = "Fixture/Filtered_Variant_Drops_Field.rs"]
pub mod Filtered_Variant_Drops_Field;

#[path = "Fixture/Refuses_Malformed_Model.rs"]
pub mod Refuses_Malformed_Model;
