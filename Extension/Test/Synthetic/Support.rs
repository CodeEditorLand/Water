//! # LibraryExtension::Test::Synthetic::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Path.rs"]
pub mod Path;

#[path = "Support/Model.rs"]
pub mod Model;

#[path = "Support/Fixture.rs"]
pub mod Fixture;

#[path = "Support/Assert.rs"]
pub mod Assert;

#[path = "Support/Run.rs"]
pub mod Run;
