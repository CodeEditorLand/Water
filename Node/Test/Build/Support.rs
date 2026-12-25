//! # Node::Test::Build::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Files.rs"]
pub mod Files;

#[path = "Support/Repo.rs"]
pub mod Repo;

#[path = "Support/Util.rs"]
pub mod Util;

#[path = "Support/Consts.rs"]
pub mod Consts;
