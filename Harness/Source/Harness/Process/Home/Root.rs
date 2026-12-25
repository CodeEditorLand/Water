//! # Harness::Harness::Process::Home::Root: Root
//!
//! ## Contract
//!
//! - Leaf `Root` of `Harness::Harness::Process::Home`; the parent router
//!   contract applies.

/// The `Element/Water/Harness` root directory.
pub fn Fn() -> &'static Path { Path::new(env!("CARGO_MANIFEST_DIR")) }

use std::path::Path;
