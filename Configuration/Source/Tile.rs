//! # LibraryWater::Tile: the preserved port row (what lands)
//!
//! ## Contract
//!
//! - `Struct` is the durable row: `ID` (`<Route>/<Surface>`), `Route`,
//!   `Surface`, `Provider`, `Handler`, `To`, `Via`, `State`, `Parent`, `Depth`,
//!   `Flow`, `Owner`, `Evidence` and `Digest`.
//! - `From::Fn(Wafer:&Wafer::Struct) -> Tile::Struct`: converts a development
//!   `Wafer` into this preserved row.
//! - `MUST` carry the source `Wafer` fields unchanged, with `Digest` computed
//!   from that `Wafer`.
//!
//! ## Limits
//!
//! - Nothing at this level: a Tile is the sealed output of a Wafer; this file
//!   does not persist the row to `Water.redb` or `Tile/`.

#[path = "Tile/From.rs"]
pub mod From;

/// A preserved port row (what lands).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Key: `<Route>/<Surface>` (clone: `<base>@<depth>`).
	pub ID:String,

	/// Weave id, e.g. `R3`.
	pub Route:String,

	/// Surface id, e.g. `VSCodeAPI/workspace/openTextDocument`.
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
