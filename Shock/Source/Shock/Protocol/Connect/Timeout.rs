//! # Shock::Protocol::Connect::Timeout: handshake timeout
//!
//! ## Contract
//!
//! - `Const`: the 10-second handshake timeout so a stalled socket cannot hang a
//!   batch.
//!
//! ## Limits
//!
//! - Fixed duration; it is not configurable.

/// Handshake timeout so a stalled socket cannot hang a batch.
pub(super) const Const:std::time::Duration =
	std::time::Duration::from_secs(10);
