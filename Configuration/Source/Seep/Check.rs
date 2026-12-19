//! # Seep::Check: validate a hop against the hop matrix
//!
//! ## What this is
//!
//! Decides whether a seep may cross `From → To` with `Transport` and
//! `Abilities`, applying the hop matrix: S→C refused (`Capability_Needs_Host`),
//! C→C not modelled, S→H only as compile-time collapse, and the transport must
//! be legal on the wire (`Transport_Unavailable`).
//!
//! ## What it refuses
//!
//! - `Unknown_Port`, `Transport_Unavailable`, `Capability_Needs_Host`,
//!   `Not_Modelled`, `Collapse_Only`.

/// Validates and builds a Seep row.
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

	let Direction = if Abilities.iter().any(|Item| *Item == "Tee") {
		"event"
	} else {
		"request"
	};

	let mut Row = crate::Seep::Struct {
		ID:format!("seep:{}/{}", From, To),

		From:From.into(),

		To:To.into(),

		Transport:Transport.into(),

		Abilities:Abilities.iter().map(|Item| Item.to_string()).collect(),

		Direction:Direction.into(),

		Lossless:true,

		Idempotent:false,

		Bounded:true,

		Guarded:true,

		SkipHost:false,

		Flow:Flow.into(),

		Depth,

		Digest:String::new(),
	};

	Row.Digest = crate::Seal::Fn(&format!(
		"{}|{}|{}|{}|{}|{}",
		Row.ID, Row.From, Row.To, Row.Transport, Row.Flow, Row.Depth
	));

	Ok(Row)
}
