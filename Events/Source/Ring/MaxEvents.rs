//! # Events::Ring::MaxEvents: the in-memory ring bound
//!
//! ## Contract
//!
//! - `Fn() -> usize`: reads `WATER_MAX_EVENTS` and returns the bound, default
//!   `100000`, never below `1`.
//! - `MUST` return at least `1` (mechanism: `.max(1)`).
//! - Refuses an unparsable value by falling back to the default (mechanism:
//!   `Option::and_then`/`unwrap_or`); `0` parses and is then clamped to `1`.
//!
//! ## Limits
//!
//! - Reads the environment on every call; it does not cache the value.
//! - A non-UTF-8 variable is treated as unset.

/// Returns the maximum number of rows kept in memory.
pub fn Fn() -> usize {

	std::env::var("WATER_MAX_EVENTS")
		.ok()
		.and_then(|Item| Item.parse::<usize>().ok())
		.unwrap_or(100000)
		.max(1)
}
