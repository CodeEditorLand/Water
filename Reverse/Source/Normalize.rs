//! # WaterReverse::Normalize: exact 1:1 port normalization
//!
//! ## What this is
//!
//! Delegates to `WaterCore::Surface::Normalize`: the whole port when declared,
//! otherwise its final `/`-separated segment when declared.
//!
//! ## What it refuses
//!
//! - Nothing: returns `None` for a gap row.

use std::collections::BTreeSet;

pub fn Fn(Port:&str, Symbols:&BTreeSet<String>) -> Option<String> {
	WaterCore::Surface::Normalize(Port, Symbols)
}
