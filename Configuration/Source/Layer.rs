//! # Water::Layer: middleware row over a tile
//!
//! ## What this is
//!
//! A Layer is a data row over a Tile: kind, handler, precedence (tens: 10, 20,
//! 30), optional `When` condition, state and digest. `Layer::Chain` orders the
//! chain and refuses precedence collisions; the chain runs as an onion around
//! the provider.
//!
//! ## What it refuses
//!
//! - A duplicate precedence: refused by `Layer::Chain`
//!   (`Precedence_Collision`).

pub mod Chain;

/// Middleware row over a tile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Key: `<tile>#<precedence>/<Kind>`.
	pub ID:String,

	/// Tile id this layer wraps.
	pub Tile:String,

	/// Layer kind.
	pub Kind:crate::LayerKind::Enum,

	/// Handler symbol.
	pub Handler:String,

	/// Ordering: ascending, tens.
	pub Precedence:u32,

	/// Optional condition (`DefineExpr`).
	pub When:String,

	/// `Draft`, `Proposed`, `Active`, `Canary`, `Bypassed`, `Conflict`,
	/// `Retired`, `Archived`.
	pub State:String,

	/// Why this layer exists.
	pub Why:String,

	/// sha256 seal of the layer row.
	pub Digest:String,
}
