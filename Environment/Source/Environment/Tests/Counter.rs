//! # Environment::Environment::Tests::Counter: scratch directory counter
//!
//! ## Contract
//!
//! - `Const: AtomicUsize`: unique suffix for scratch directories within this
//!   test binary.
//!
//! ## Limits
//!
//! - Process-local counter; not shared across test binaries.

/// Unique suffix for scratch directories within this test binary.
pub(super) static Const:AtomicUsize = AtomicUsize::new(0);

use std::sync::atomic::AtomicUsize;
