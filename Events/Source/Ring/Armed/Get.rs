//! # Events::Ring::Armed::Get: read the probe switch
//!
//! ## Contract
//!
//! - `Fn() -> bool`: loads the flag with `SeqCst` ordering.
//!
//! ## Limits
//!
//! - Never fails; it only reads the atomic flag.

use std::sync::atomic::Ordering;

/// Reads the switch.
pub fn Fn() -> bool { super::Flag::Const.load(Ordering::SeqCst) }
