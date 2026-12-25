//! # Flow::Test::RouteRecord::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Fixture.rs"]
pub mod Fixture;

#[path = "Support/Count.rs"]
pub mod Count;

#[path = "Support/Summary.rs"]
pub mod Summary;

#[path = "Support/Expected.rs"]
pub mod Expected;
