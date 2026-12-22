//! # LibraryWater::Report: one loop pass summary
//!
//! ## Contract
//!
//! - `Struct`: summary of one `Splash::Run` pass: `Tile` (wafer rows),
//!   `Active`, `Clone`, `Gap`, `Profile`, `Events`, `Receipt`, `Layer`,
//!   `Produced` tiles and sha256 `Digest`.
//! - Refuses nothing at this level: plain data struct (mechanism: type).
//!
//! ## Limits
//!
//! - Does not validate counts; `Splash::Run` owns them.
//! - `Digest` covers only `Tile|Active|Clone|Gap|Profile|Receipt` as formatted
//!   by `Splash::Run`; it does not cover `Events`, `Layer`, or `Produced`.

/// Summary of one Splash loop pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Number of tiles in the pass.
	pub Tile:usize,

	/// Tiles whose state is `Active`.
	pub Active:usize,

	/// Clone tiles created on re-entry.
	pub Clone:usize,

	/// Gap rows.
	pub Gap:usize,

	/// Profile rows.
	pub Profile:usize,

	/// Observed events.
	pub Events:usize,

	/// Receipts produced.
	pub Receipt:usize,

	/// Layers added to the chain.
	pub Layer:usize,

	/// The Tile structs produced by the pass.
	pub Produced:Vec<crate::Tile::Struct>,

	/// sha256 seal of the pass.
	pub Digest:String,
}
