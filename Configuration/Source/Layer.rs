//! # LibraryWater::Layer: middleware row over a tile
//!
//! ## Contract
//!
//! - `Struct`: one layer row over a tile carrying `ID`, `Tile`, `Kind`,
//!   `Handler`, `Precedence` (ascending, tens), optional `When`, `State`,
//!   `Why`, and `Digest`.
//! - Refuses nothing at this level: `Layer::Chain` owns ordering and refuses
//!   duplicate precedence as `Precedence_Collision` (mechanism: child module
//!   `Result`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Layer::Chain` owns chain
//!   ordering and precedence validation.
//! - Does not validate `Kind`, `State`, `Why`, or `Digest` values.

/// Orders layers and refuses precedence collisions.
#[path = "Layer/Chain.rs"]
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
