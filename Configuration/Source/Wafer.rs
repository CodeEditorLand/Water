//! # LibraryWater::Wafer: the development mechanism unit (working row)
//!
//! ## Contract
//!
//! - `Struct` is the working row keyed `<Route>/<Surface>`, carrying
//!   `Provider`, `Handler`, `To`, `Via`, `State`, `Parent`, `Depth`, `Flow`,
//!   `Owner`, `Evidence` and `Digest`.
//! - `New::Fn(Route:&str, Surface:&str) -> Struct`: creates a row at `Unbound`
//!   with `Provider = "Upstream"`, `Via = "InProcess"`, zero `Depth` and empty
//!   `Parent`, `Flow`, `Handler`, `Owner` and `Evidence`, then seals `Digest`
//!   via `Wafer::Transition::Digest_Of::Fn`.
//! - `MUST` compute `ID` as `<Route>/<Surface>`.
//!
//! ## Limits
//!
//! - This file owns no transition legality; `Wafer::Transition` owns the state
//!   machine and refuses an unknown transition with a typed error.

#[path = "Wafer/Clone.rs"]
pub mod Clone;

#[path = "Wafer/New.rs"]
pub mod New;

#[path = "Wafer/Transition.rs"]
pub mod Transition;

/// A port resolved for one weave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Key: `<Route>/<Surface>`.
	pub ID:String,

	/// Weave id, e.g. `R3`.
	pub Route:String,

	/// Surface id, e.g. `VSCodeAPI/workspace/openTextDocument`.
	pub Surface:String,

	/// `Native`, `Upstream`, `Discard`, `Relay`, `Emulated`.
	pub Provider:String,

	/// Handler symbol when Native.
	pub Handler:String,

	/// Relay target when Relay.
	pub To:String,

	/// Transport: `InProcess`, `RPCProtocol`, `ShellIPC`, `WebSocket`,
	/// `HTTP`, `Pipe`, `Socket`, `MessagePort`, `stdio`, `Upstream`.
	pub Via:String,

	/// Current state.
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
