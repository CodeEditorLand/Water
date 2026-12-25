//! # Schema::Test::Schema::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Repo.rs"]
pub mod Repo;

#[path = "Support/Real_Features.rs"]
pub mod Real_Features;

#[path = "Support/Real_ExtHost.rs"]
pub mod Real_ExtHost;

#[path = "Support/Real_Dts.rs"]
pub mod Real_Dts;

#[path = "Support/Fixture.rs"]
pub mod Fixture;

#[path = "Support/Real_Protocol.rs"]
pub mod Real_Protocol;
