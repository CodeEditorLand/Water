//! # Harness::Test::Harness::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/EditorTree.rs"]
pub mod EditorTree;

#[path = "Support/EventRow.rs"]
pub mod EventRow;

#[path = "Support/EventMeta.rs"]
pub mod EventMeta;
