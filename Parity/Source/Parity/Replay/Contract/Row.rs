//! # Parity::Parity::Replay::Contract::Row: Row
//!
//! ## Contract
//!
//! - Leaf `Row` of `Parity::Parity::Replay::Contract`; the parent router
//!   contract applies.

/// One generated `Surfaces.rs` row: provider plus tile and state metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Dispatch provider (`Native`, `Relay`, `Discard`, or `Passthrough`).
	pub Provider:String,

	/// Tile id the row routes to.
	pub Tile:String,

	/// Row state (`ProductTile` or `Override`).
	pub State:String,
}
