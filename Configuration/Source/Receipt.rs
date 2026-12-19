//! # Water::Receipt: append-only evidence of a transition
//!
//! ## What this is
//!
//! One receipt row per promotion/retirement/rollback: before state, after
//! state, by whom, why, evidence and digest.
//!
//! ## What it refuses
//!
//! - Nothing: receipts are append-only; the caller never overwrites one.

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
