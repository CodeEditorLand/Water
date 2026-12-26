//! # LibraryWater::Wafer::New: create a Wafer row
//!
//! ## Contract
//!
//! - `Struct::New(Route:&str, Surface:&str) -> Struct`: creates a row at
//!   `Unbound` with `Provider = "Upstream"`, `Via = "InProcess"`, zero `Depth`
//!   and empty `Parent`, `Flow`, `Handler`, `Owner` and `Evidence`, then seals
//!   `Digest` via `Wafer::Transition::Digest_Of::Fn`.
//! - `MUST` compute `ID` as `<Route>/<Surface>`.
//!
//! ## Limits
//!
//! - Total constructor; does not validate `Route` or `Surface`.

impl Struct {

	/// Creates a new Wafer at `Unbound` with `Upstream`/`InProcess` defaults.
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

		Wafer.Digest = crate::Wafer::Transition::Digest_Of::Fn(&Wafer);

		Wafer
	}
}

use super::Struct;
