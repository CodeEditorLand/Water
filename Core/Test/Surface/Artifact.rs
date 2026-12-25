//! # Core::Test::Surface::Artifact: Artifact tests

//! ## Contract
//!
//! - Declares `Rows_Are_Deterministic_And_Resolve_Aliases`,
//!   `Table_Writes_Deterministic_JSON_Rust_And_TypeScript`,
//!   `Load_Validates_Table_JSON`,
//!   `Dictionary_Augment_Adds_Observed_Surfaces_Deterministically`,
//!   `Table_Augments_Candidates_With_Observed_Surfaces`; each child owns its
//!   test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Artifact/Rows_Are_Deterministic_And_Resolve_Aliases.rs"]
pub mod Rows_Are_Deterministic_And_Resolve_Aliases;

#[path = "Artifact/Table_Writes_Deterministic_JSON_Rust_And_TypeScript.rs"]
pub mod Table_Writes_Deterministic_JSON_Rust_And_TypeScript;

#[path = "Artifact/Load_Validates_Table_JSON.rs"]
pub mod Load_Validates_Table_JSON;

#[path = "Artifact/Dictionary_Augment_Adds_Observed_Surfaces_Deterministically.rs"]
pub mod Dictionary_Augment_Adds_Observed_Surfaces_Deterministically;

#[path = "Artifact/Table_Augments_Candidates_With_Observed_Surfaces.rs"]
pub mod Table_Augments_Candidates_With_Observed_Surfaces;
