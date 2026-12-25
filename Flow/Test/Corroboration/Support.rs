//! # Flow::Test::Corroboration::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Write.rs"]
pub mod Write;

#[path = "Support/Fixture.rs"]
pub mod Fixture;
