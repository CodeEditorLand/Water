//! # Map::Test::Map::Map: Map tests

//! ## Contract
//!
//! - Declares `Fn_Refuses_Missing_Dictionary`, `Fn_Refuses_Empty_Surfaces`, `Fn_Refuses_Malformed_Dictionary`, `Fn_Writes_Schema_Derived_Exact_Rows`, `Fn_Augments_Candidates_With_Observed_Surfaces`, `Fn_Refuses_Malformed_Coverage`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Fn_Refuses_Missing_Dictionary;
pub mod Fn_Refuses_Empty_Surfaces;
pub mod Fn_Refuses_Malformed_Dictionary;
pub mod Fn_Writes_Schema_Derived_Exact_Rows;
pub mod Fn_Augments_Candidates_With_Observed_Surfaces;
pub mod Fn_Refuses_Malformed_Coverage;
