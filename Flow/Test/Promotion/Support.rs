//! # Flow::Test::Promotion::Support: shared test fixtures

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

#[path = "Support/Prepared.rs"]
pub mod Prepared;

#[path = "Support/Row.rs"]
pub mod Row;
