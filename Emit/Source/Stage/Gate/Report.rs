//! # Emit::Gate::Report: outcome of a passing product-boundary check
//!
//! ## Contract
//!
//! - `Struct`: exposes the requested `Total`, `Product` and `Refused` counts,
//!   the sorted `Sample` of refused surfaces, and the ledger `Ledger_Total` /
//!   `Ledger_ProductTile` counts.
//!
//! ## Limits
//!
//! - A plain record; `Require::Fn` builds it.

/// Outcome of a passing product-boundary check.
pub struct Struct {

	/// Number of unique requested surfaces.
	pub Total:usize,

	/// Number of requested surfaces that are `ProductTile`.
	pub Product:usize,

	/// Number of requested surfaces refused as non-product.
	pub Refused:usize,

	/// First five sorted refused surfaces, for the refusal report.
	pub Sample:Vec<String>,

	/// Number of surface rows in the ledger.
	pub Ledger_Total:usize,

	/// Number of `ProductTile` rows in the ledger.
	pub Ledger_ProductTile:usize,
}
