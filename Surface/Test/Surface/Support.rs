//! # Surface::Test::Surface::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Repo.rs"]
pub mod Repo;

#[path = "Support/ProviderType_Fixture.rs"]
pub mod ProviderType_Fixture;

#[path = "Support/Real_Model.rs"]
pub mod Real_Model;

#[path = "Support/Tree.rs"]
pub mod Tree;
