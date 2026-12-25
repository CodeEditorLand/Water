//! # Parity::Test::Parity::Support: shared test fixtures

//! ## Contract
//!
//! - Declares the shared helper and constant leaves used by this test target.

//! ## Limits
//!
//! - Tests only; no production code.

#[path = "Support/Model.rs"]
pub mod Model;

#[path = "Support/Events.rs"]
pub mod Events;

#[path = "Support/Surfaces.rs"]
pub mod Surfaces;

#[path = "Support/Text.rs"]
pub mod Text;
