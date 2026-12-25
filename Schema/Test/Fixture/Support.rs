//! # Schema::Test::Fixture::Support: shared test fixtures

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

#[path = "Support/Real_Model.rs"]
pub mod Real_Model;

#[path = "Support/Same_Program.rs"]
pub mod Same_Program;

#[path = "Support/NOTEBOOK_SIGNATURE.rs"]
pub mod NOTEBOOK_SIGNATURE;

#[path = "Support/HOVER_SIGNATURE.rs"]
pub mod HOVER_SIGNATURE;

#[path = "Support/CODE_ACTIONS_SIGNATURE.rs"]
pub mod CODE_ACTIONS_SIGNATURE;

#[path = "Support/MINIMAL_FEATURES.rs"]
pub mod MINIMAL_FEATURES;

#[path = "Support/MINIMAL_EXTHOST.rs"]
pub mod MINIMAL_EXTHOST;
