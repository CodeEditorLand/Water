//! # Events::Ring::Armed::Set: set the probe switch
//!
//! ## Contract
//!
//! - `Fn(Enabled:bool)`: stores `Enabled` with `SeqCst` ordering.
//!
//! ## Limits
//!
//! - Never fails; it only toggles the atomic flag.

/// Sets the switch.
pub fn Fn(Enabled:bool) {
	super::Flag::Const.store(Enabled, Ordering::SeqCst);
}

use std::sync::atomic::Ordering;
