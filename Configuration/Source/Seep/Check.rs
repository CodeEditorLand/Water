//! # LibraryWater::Seep::Check: validate a hop against the hop matrix
//!
//! ## Contract
//!
//! - `Fn(Fabric:&crate::Fabric::Struct, From:&str, To:&str, Transport:&str,
//!   Abilities:&[&str], Flow:&str, Depth:u16) -> Result<crate::Seep::Struct,
//!   String>`: resolves `From` and `To` in `Fabric`, checks `Fabric::Legal` for
//!   `Transport`, applies the role matrix (`Capability`→`Capability` refused,
//!   `Surface`→`Capability` refused, `Surface`→`Host` refused), and returns a
//!   `Seep` row with `ID` `seep:<From>/<To>`, `Direction` `event` when an
//!   ability is `Tee` else `request`, `Bounded`/`Guarded`/`Lossless` true,
//!   `Idempotent`/`SkipHost` false, and sha256 `Digest` over
//!   `ID|From|To|Transport|Flow|Depth`.
//! - Refuses an unknown endpoint with `Unknown_Port`, an illegal transport with
//!   `Transport_Unavailable`, `Capability`→`Capability` with `Not_Modelled`,
//!   `Surface`→`Capability` with `Capability_Needs_Host`, and `Surface`→`Host`
//!   with `Collapse_Only` (mechanism: `Result` early returns).
//!
//! ## Limits
//!
//! - Does not check for a `Wire` between the endpoints, validate ability names,
//!   or enforce a depth bound.
//! - `Digest` excludes `Abilities`; the invariant flags are hardcoded and not
//!   derived from the inputs.

/// Validates and builds a Seep row.
///
/// # Errors
///
/// Returns `Unknown_Port`, `Transport_Unavailable`, `Not_Modelled`,
/// `Capability_Needs_Host`, or `Collapse_Only`.
pub fn Fn(
	Fabric:&crate::Fabric::Struct,

	From:&str,

	To:&str,

	Transport:&str,

	Abilities:&[&str],

	Flow:&str,

	Depth:u16,
) -> Result<crate::Seep::Struct, String> {

	let Some(A) = Fabric.Find(From) else {
		return Err("Unknown_Port".into());
	};

	let Some(B) = Fabric.Find(To) else {
		return Err("Unknown_Port".into());
	};

	if !crate::Fabric::Legal::Fn(Fabric, From, To, Transport) {
		return Err("Transport_Unavailable".into());
	}

	use crate::Role::Enum as R;

	match (A.Role, B.Role) {
		(R::Capability, R::Capability) => {
			return Err("Not_Modelled".into());
		},

		(R::Surface, R::Capability) => {
			return Err("Capability_Needs_Host".into());
		},

		(R::Surface, R::Host) => {
			return Err("Collapse_Only".into());
		},

		_ => {},
	}

	let mut Row = crate::Seep::Struct {
		Abilities:Abilities.iter().map(|Item| Item.to_string()).collect(),

		Bounded:true,

		Depth,

		Digest:String::new(),

		Direction:(if Abilities.iter().any(|Item| *Item == "Tee") {
			"event"
		} else {
			"request"
		})
		.into(),

		Flow:Flow.into(),

		From:From.into(),

		Guarded:true,

		ID:format!("seep:{}/{}", From, To),

		Idempotent:false,

		Lossless:true,

		SkipHost:false,

		To:To.into(),

		Transport:Transport.into(),
	};

	Row.Digest = crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}",

		Row.ID, Row.From, Row.To, Row.Transport, Row.Flow, Row.Depth
	));

	Ok(Row)
}
