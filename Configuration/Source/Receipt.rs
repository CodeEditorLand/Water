//! # LibraryWater::Receipt: evidence row of a transition
//!
//! ## Contract
//!
//! - `Struct`: one transition receipt carrying `ID`, `Tile`, `Event`, `By`,
//!   `Why`, `Before`, `After`, `Evidence` and sha256 `Digest`.
//! - Refuses nothing at this level: plain data row (mechanism: type).
//!
//! ## Limits
//!
//! - Does not enforce append-only storage or uniqueness of `ID`; persistence is
//!   the caller's responsibility.
//! - Does not validate `Event` or `By` values or compute/verify `Digest`.

/// One transition receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Receipt id.
	pub ID:String,

	/// Tile id.
	pub Tile:String,

	/// Event: `Promote`, `Retire`, `Rollback`, `Reject`, ...
	pub Event:String,

	/// `human`, `agent` or `ci`.
	pub By:String,

	/// Why the transition happened.
	pub Why:String,

	/// State before.
	pub Before:String,

	/// State after.
	pub After:String,

	/// Evidence rows.
	pub Evidence:Vec<String>,

	/// sha256 seal of the receipt.
	pub Digest:String,
}
