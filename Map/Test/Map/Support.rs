//! # Map::Test::Map::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Setup.rs"]
pub mod Setup;

#[path = "Support/Map_Path.rs"]
pub mod Map_Path;

#[path = "Support/Write_Coverage.rs"]
pub mod Write_Coverage;
