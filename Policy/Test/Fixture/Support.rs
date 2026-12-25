//! # Policy::Test::Fixture::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Fixture.rs"]
pub mod Fixture;

#[path = "Support/Editor.rs"]
pub mod Editor;

#[path = "Support/Write_Events.rs"]
pub mod Write_Events;

#[path = "Support/Surface.rs"]
pub mod Surface;

#[path = "Support/Editor_With_Tests.rs"]
pub mod Editor_With_Tests;
