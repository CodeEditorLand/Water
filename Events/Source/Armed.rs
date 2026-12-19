//! # Events::Armed: the probe switch (silent until switched on)
//!
//! ## What this is
//!
//! One process-wide `AtomicBool`, `false` by default: the probe is attached and
//! hooks are installed, but `record` ignores calls until a switch event sets it
//! `true`. `off` returns it to silent.
//!
//! ## What it refuses
//!
//! - Nothing: a plain atomic flag.

use std::sync::atomic::{AtomicBool, Ordering};

static Armed:AtomicBool = AtomicBool::new(false);

/// Sets the switch.
pub fn Set(Enabled:bool) {
	Armed.store(Enabled, Ordering::SeqCst);
}

/// Reads the switch.
pub fn Get() -> bool {
	Armed.load(Ordering::SeqCst)
}
