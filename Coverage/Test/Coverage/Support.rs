//! # Coverage::Test::Coverage::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Model.rs"]
pub mod Model;

#[path = "Support/Fixture.rs"]
pub mod Fixture;

#[path = "Support/Text.rs"]
pub mod Text;
