//! # Core::Test::Surface::Schema: Schema tests

//! ## Contract
//!
//! - Declares `Declared_Callable_Fields_And_API_Are_Exact`,
//!   `Dictionary_Extracts_Deduplicates_And_Validates`,
//!   `Aliases_Exclude_Callable_Paths_But_Not_Fields`,
//!   `Normalize_Is_Exact_And_Schema_First`,
//!   `Gate_Accepts_Known_Identifiers_And_Refuses_Invalid_Ones`; each child owns
//!   its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Schema/Declared_Callable_Fields_And_API_Are_Exact.rs"]
pub mod Declared_Callable_Fields_And_API_Are_Exact;

#[path = "Schema/Dictionary_Extracts_Deduplicates_And_Validates.rs"]
pub mod Dictionary_Extracts_Deduplicates_And_Validates;

#[path = "Schema/Aliases_Exclude_Callable_Paths_But_Not_Fields.rs"]
pub mod Aliases_Exclude_Callable_Paths_But_Not_Fields;

#[path = "Schema/Normalize_Is_Exact_And_Schema_First.rs"]
pub mod Normalize_Is_Exact_And_Schema_First;

#[path = "Schema/Gate_Accepts_Known_Identifiers_And_Refuses_Invalid_Ones.rs"]
pub mod Gate_Accepts_Known_Identifiers_And_Refuses_Invalid_Ones;
