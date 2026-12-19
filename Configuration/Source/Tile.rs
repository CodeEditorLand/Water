//! # Water::Tile: a port resolved for one weave
//!
//! ## What this is
//!
//! The single unit of measurement: a sealed JSON row keyed
//! `<Route>/<Surface>`, carrying provider, handler, relay target/transport,
//! parity, state, clone frame, owner, evidence and digest. `Tile::Transition`
//! owns the state machine; `Tile::New` starts at `Unbound`.
//!
//! ## What it refuses
//!
//! - An unknown transition: refused by `Tile::Transition` with a typed error.

pub mod Clone;

pub mod Transition;

/// A port resolved for one weave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Key: `<Route>/<Surface>`.
	pub ID:String,

	/// Weave id, e.g. `R3`.
	pub Route:String,

	/// Surface id, e.g. `VSCodeApi/workspace/openTextDocument`.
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

impl Struct {
	/// Creates a new tile at `Unbound`.
	pub fn New(Route:&str, Surface:&str) -> Struct {
		let mut Tile = Struct {
			ID:format!("{}/{}", Route, Surface),
			Route:Route.into(),
			Surface:Surface.into(),
			Provider:"Upstream".into(),
			Handler:String::new(),
			To:String::new(),
			Via:"InProcess".into(),
			State:crate::State::Enum::Unbound,
			Parent:None,
			Depth:0,
			Flow:String::new(),
			Owner:String::new(),
			Evidence:Vec::new(),
			Digest:String::new(),
		};

		Tile.Digest = crate::Tile::Transition::Digest_Of(&Tile);

		Tile
	}
}
