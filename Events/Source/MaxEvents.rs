//! # Events::MaxEvents: the ring bound
//!
//! ## What this is
//!
//! `WATER_MAX_EVENTS` (default 100000), at least 1.
//!
//! ## What it refuses
//!
//! - A zero or unparsable value: falls back to the default.

/// Returns the maximum number of rows kept in memory.
pub fn Fn() -> usize {
	std::env::var("WATER_MAX_EVENTS")
		.ok()
		.and_then(|Item| Item.parse::<usize>().ok())
		.unwrap_or(100000)
		.max(1)
}
