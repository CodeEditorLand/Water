//! # Policy::Test::Policy::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Editor.rs"]
pub mod Editor;

#[path = "Support/Surface.rs"]
pub mod Surface;

#[path = "Support/Count.rs"]
pub mod Count;

#[path = "Support/Write_Dictionary.rs"]
pub mod Write_Dictionary;
