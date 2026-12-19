//! # Water::Tile: the preserved unit (what lands)
//!
//! ## What this is
//!
//! `Tile::Struct` is the durable row saved to the repository (`Water.redb` +
//! `tiles/<Route>/<slug>.json`) and preserved for Land: key
//! `<Route>/<Surface>`, provider, handler, relay target/transport, state, clone
//! frame, owner and sealed digest. `Tile::From` converts the development
//! `Wafer` into this row.
//!
//! ## What it refuses
//!
//! - Nothing: a Tile is the sealed output of a Wafer.

pub mod From;

/// A preserved port row (what lands).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Key: `<Route>/<Surface>` (clone: `<base>@<depth>`).
	pub ID:String,

	/// Weave id, e.g. `R3`.
	pub Route:String,

	/// Surface id, e.g. `VSCodeApi/workspace/openTextDocument`.
	pub Surface:String,

	/// `Native`, `Upstream`, `Discard`, `Relay`, `Passthrough`, `Emulated`.
	pub Provider:String,

	/// Handler symbol.
	pub Handler:String,

	/// Relay target.
	pub To:String,

	/// Transport: `InProcess`, `RPCProtocol`, `ShellIPC`, ...
	pub Via:String,

	/// State.
	pub State:crate::State::Enum,

	/// Clone parent on re-entry.
	pub Parent:Option<String>,

	/// Recursion depth (0 = base).
	pub Depth:u16,

	/// Flow id of a clone.
	pub Flow:String,

	/// Lane / owner.
	pub Owner:String,

	/// Evidence rows (receipt, test, profile).
	pub Evidence:Vec<String>,

	/// sha256 seal of the row.
	pub Digest:String,
}
