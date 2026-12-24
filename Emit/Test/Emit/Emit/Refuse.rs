//! # Emit::Test::Emit::Refuse: Emit::Refuse tests
//!
//! ## Contract
//!
//! - Declares `Fn_Refuses_Empty_Dictionary`, `Fn_Refuses_Malformed_Overrides_Row`, `Fn_Refuses_Missing_Dictionary`, `Fn_Refuses_Non_Schema_Declared_Surface`, `Fn_Refuses_Non_Schema_Override_Row`, `Fn_Refuses_Non_Schema_Surface_Before_Writing`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Fn_Refuses_Empty_Dictionary;
pub mod Fn_Refuses_Malformed_Overrides_Row;
pub mod Fn_Refuses_Missing_Dictionary;
pub mod Fn_Refuses_Non_Schema_Declared_Surface;
pub mod Fn_Refuses_Non_Schema_Override_Row;
pub mod Fn_Refuses_Non_Schema_Surface_Before_Writing;
