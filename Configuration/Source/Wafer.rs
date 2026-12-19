//! # Water::Wafer: the development mechanism unit (working row)
//!
//! ## What this is
//!
//! The unit Water works with while developing: a working row keyed
//! `<Route>/<Surface>`, carrying provider, handler, relay target/transport,
//! parity, state, clone frame, owner, evidence and digest. `Wafer::Transition`
//! owns the state machine; `Tile::New` starts at `Unbound`.
//!
//! ## What it refuses
//!
//! - An unknown transition: refused by `Wafer::Transition` with a typed error.

pub mod Clone;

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

impl Struct {
	/// Creates a new chip at `Unbound`.
	pub fn New(Route:&str, Surface:&str) -> Struct {
		let mut Wafer = Struct {
			Depth:0,

			Digest:String::new(),

			Evidence:Vec::new(),

			Flow:String::new(),

			Handler:String::new(),

			ID:format!("{}/{}", Route, Surface),

			Owner:String::new(),

			Parent:None,

			Provider:"Upstream".into(),

			Route:Route.into(),

			State:crate::State::Enum::Unbound,

			Surface:Surface.into(),

			To:String::new(),

			Via:"InProcess".into(),
		};

		Wafer.Digest = crate::Wafer::Transition::Digest_Of(&Wafer);

		Wafer
	}
}
