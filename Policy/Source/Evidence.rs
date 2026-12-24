//! # Policy::Evidence: VS Code test corroboration, scenario metadata and span helpers
//!
//! ## Contract
//!
//! - `Corroborate` collects VS Code test corroboration with source spans.
//! - `Scenario` collects VS Code test scenario metadata with source spans.
//! - `Test_Source` holds shared test file discovery and span helpers.
//! - `Tests` holds shared single-parse test-file helpers.
//!
//! ## Limits
//!
//! - Schema index: declaration file; each child owns its contract and refusals.

pub mod Corroborate;

pub mod Scenario;

pub mod Test_Source;

pub mod Tests;
