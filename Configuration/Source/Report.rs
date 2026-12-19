//! # Water::Report: one loop pass summary
//!
//! ## What this is
//!
//! The summary returned by `Splash::Run`: counts of tiles, active tiles, gap
//! rows, profiles, events, receipts and layers plus a digest of the pass.
//!
//! ## What it refuses
//!
//! - Nothing: a pass always reports its counts.

/// Summary of one Splash loop pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Tiles written.
	pub Tiles:usize,

	/// Tiles promoted to `Active`.
	pub Active:usize,

	/// Clone tiles created on re-entry.
	pub Clones:usize,

	/// Gap rows.
	pub Gap:usize,

	/// Profile rows.
	pub Profiles:usize,

	/// Observed events.
	pub Events:usize,

	/// Receipts written.
	pub Receipts:usize,

	/// Layers in the chain.
	pub Layers:usize,

	/// The Tile structs produced by the pass.
	pub Produced:Vec<crate::Tile::Struct>,

	/// sha256 seal of the pass.
	pub Digest:String,
}
