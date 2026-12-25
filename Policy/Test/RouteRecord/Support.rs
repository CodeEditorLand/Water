//! # Policy::Test::RouteRecord::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Editor.rs"]
pub mod Editor;

#[path = "Support/Write_Dictionary.rs"]
pub mod Write_Dictionary;

#[path = "Support/Summary.rs"]
pub mod Summary;

#[path = "Support/Expected.rs"]
pub mod Expected;
