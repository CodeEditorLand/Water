//! # Events::Armed: the probe switch (silent until switched on)
//!
//! ## Contract
//!
//! - `Armed: AtomicBool` is `false` by default: hooks may be installed, but the
//!   probe record path ignores calls until `Set(true)`.
//! - `Set(Enabled:bool)`: stores `Enabled` with `SeqCst` ordering.
//! - `Get() -> bool`: loads the flag with `SeqCst` ordering.
//!
//! ## Limits
//!
//! - A plain atomic flag; it installs or removes no hooks and never fails.

use std::sync::atomic::{AtomicBool, Ordering};

/// Process-wide probe switch; `false` until `Set(true)`.
static Armed:AtomicBool = AtomicBool::new(false);

/// Sets the switch.
pub fn Set(Enabled:bool) { Armed.store(Enabled, Ordering::SeqCst); }

/// Reads the switch.
pub fn Get() -> bool { Armed.load(Ordering::SeqCst) }
