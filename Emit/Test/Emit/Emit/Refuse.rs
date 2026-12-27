//! # Emit::Test::Emit::Refuse: Emit::Refuse tests
//!
//! ## Contract
//!
//! - Declares `Fn_Refuses_Empty_Dictionary`,
//!   `Fn_Refuses_Malformed_Overrides_Row`,
//!   `Fn_Refuses_Map_Without_Files_Array`, `Fn_Refuses_Missing_Dictionary`,
//!   `Fn_Refuses_Non_Schema_Declared_Surface`,
//!   `Fn_Refuses_Non_Schema_Override_Row`,
//!   `Fn_Refuses_Non_Schema_Surface_Before_Writing`; each child owns its test
//!   or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Refuse/Fn_Refuses_Empty_Dictionary.rs"]
pub mod Fn_Refuses_Empty_Dictionary;

#[path = "Refuse/Fn_Refuses_Malformed_Overrides_Row.rs"]
pub mod Fn_Refuses_Malformed_Overrides_Row;

#[path = "Refuse/Fn_Refuses_Missing_Dictionary.rs"]
pub mod Fn_Refuses_Missing_Dictionary;

#[path = "Refuse/Fn_Refuses_Map_Without_Files_Array.rs"]
pub mod Fn_Refuses_Map_Without_Files_Array;

#[path = "Refuse/Fn_Refuses_Non_Schema_Declared_Surface.rs"]
pub mod Fn_Refuses_Non_Schema_Declared_Surface;

#[path = "Refuse/Fn_Refuses_Non_Schema_Override_Row.rs"]
pub mod Fn_Refuses_Non_Schema_Override_Row;

#[path = "Refuse/Fn_Refuses_Non_Schema_Surface_Before_Writing.rs"]
pub mod Fn_Refuses_Non_Schema_Surface_Before_Writing;
