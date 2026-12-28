//! # Emit::Gate::States: accepted R2P2 states
//!
//! ## Contract
//!
//! - `Const:&[&str]`: accepted R2P2 states; only `ProductTile` may emit product
//!   rows.
//!
//! ## Limits
//!
//! - A fixed literal list.

/// Accepted R2P2 states; only `ProductTile` may emit product rows.
pub(super) const Const:&[&str] = &[
	"DriverCandidate",

	"Observed",

	"Classified",

	"Corroborated",

	"ProductTile",

	"Gap",
];
