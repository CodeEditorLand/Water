//! # Policy::Test::Scenario::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Editor.rs"]
pub mod Editor;

#[path = "Support/Fixture.rs"]
pub mod Fixture;
