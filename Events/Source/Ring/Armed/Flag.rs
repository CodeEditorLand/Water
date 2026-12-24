//! # Events::Ring::Armed::Flag: the process-wide probe switch
//!
//! ## Contract
//!
//! - `Const: AtomicBool` is `false` until `Set::Fn(true)`.
//!
//! ## Limits
//!
//! - A plain atomic; it installs or removes no hooks.

use std::sync::atomic::AtomicBool;

/// Process-wide probe switch; `false` until `Set(true)`.
pub(super) static Const:AtomicBool = AtomicBool::new(false);
