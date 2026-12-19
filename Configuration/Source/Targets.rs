//! # Water::Targets: split a comma-separated target list
//!
//! ## What this is
//!
//! Splits a comma-separated target list into exact target strings.
//!
//! ## What it refuses
//!
//! - Nothing: pure split.

pub fn Fn(Text:&str) -> Vec<String> {
	Text.split(',').map(|Item| Item.to_string()).collect()
}
