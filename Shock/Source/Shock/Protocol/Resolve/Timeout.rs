//! # Shock::Protocol::Resolve::Timeout: HTTP list timeout
//!
//! ## Contract
//!
//! - `Const`: the 5-second HTTP timeout for `/json/list`, so a black-holed
//!   inspector cannot stall a batch.
//!
//! ## Limits
//!
//! - Fixed duration; it is not configurable.

/// HTTP timeout for `/json/list`, so a black-holed inspector cannot stall a
/// batch.
pub(super) const Const:std::time::Duration =
	std::time::Duration::from_secs(5);
