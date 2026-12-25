//! # Map::Test::Map::Map: Map tests

//! ## Contract
//!
//! - Declares `Fn_Refuses_Missing_Dictionary`, `Fn_Refuses_Empty_Surfaces`,
//!   `Fn_Refuses_Malformed_Dictionary`, `Fn_Writes_Schema_Derived_Exact_Rows`,
//!   `Fn_Augments_Candidates_With_Observed_Surfaces`,
//!   `Fn_Refuses_Malformed_Coverage`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Map/Fn_Refuses_Missing_Dictionary.rs"]
pub mod Fn_Refuses_Missing_Dictionary;

#[path = "Map/Fn_Refuses_Empty_Surfaces.rs"]
pub mod Fn_Refuses_Empty_Surfaces;

#[path = "Map/Fn_Refuses_Malformed_Dictionary.rs"]
pub mod Fn_Refuses_Malformed_Dictionary;

#[path = "Map/Fn_Writes_Schema_Derived_Exact_Rows.rs"]
pub mod Fn_Writes_Schema_Derived_Exact_Rows;

#[path = "Map/Fn_Augments_Candidates_With_Observed_Surfaces.rs"]
pub mod Fn_Augments_Candidates_With_Observed_Surfaces;

#[path = "Map/Fn_Refuses_Malformed_Coverage.rs"]
pub mod Fn_Refuses_Malformed_Coverage;
