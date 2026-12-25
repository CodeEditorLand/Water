//! # Reverse::Test::Reverse::Artifacts: Artifacts tests

//! ## Contract
//!
//! - Declares `Clears_Stale_Artifacts`,
//!   `Artifacts_Are_Valid_Rust_Keyed_By_Surface`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Artifacts/Clears_Stale_Artifacts.rs"]
pub mod Clears_Stale_Artifacts;

#[path = "Artifacts/Artifacts_Are_Valid_Rust_Keyed_By_Surface.rs"]
pub mod Artifacts_Are_Valid_Rust_Keyed_By_Surface;
