//! # LibraryExtension::Test::Probe::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Helper.rs"]
pub mod Helper;

#[path = "Support/Source.rs"]
pub mod Source;

#[path = "Support/Compiled.rs"]
pub mod Compiled;
