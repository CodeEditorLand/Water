//! # Shock::Protocol::Request::Timeout: round-trip timeout
//!
//! ## Contract
//!
//! - `Const`: the 10-second round-trip timeout for one request/response
//!   exchange.
//!
//! ## Limits
//!
//! - Fixed duration; it covers both send and read.

/// Round-trip timeout for one request/response exchange.
pub(super) const Const:std::time::Duration =
	std::time::Duration::from_secs(10);
