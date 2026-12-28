//! # Fabric::Enumerate: validate a technology selection into a weave
//!
//! ## Contract
//!
//! - `Fn(Fabric:&crate::Fabric::Struct, ID:&str, Selection:&BBTreeMap<String,
//!   String>) -> Result<crate::Weave::Struct, String>`: validates that every
//!   port has a selection entry whose technology is in that port's `Techs`, and
//!   that every wire has at least one transport legal for both endpoints, then
//!   returns a `Weave` with `ID` and the cloned selection.
//! - Refuses a port missing from `Selection` as `Weave_Missing_Port:<Port>`
//!   (mechanism: `Result`).
//! - Refuses a technology not in a port's `Techs` as
//!   `Weave_Unknown_Tech:<Port>:<Tech>` (mechanism: `Result`).
//! - Refuses a wire with no legal transport as
//!   `Weave_Illegal_Wire:<From>-><To>` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Checks one candidate selection rather than searching for a satisfying one.
//! - Does not reject extra `Selection` entries that name no port.
//! - Does not reject duplicate port ids or validate wire atoms.

/// Validates `Selection` against `Fabric` and returns the weave.
pub fn Fn(
	Fabric:&crate::Fabric::Struct,

	ID:&str,

	Selection:&BBTreeMap<String, String>,
) -> Result<crate::Weave::Struct, String> {

	for Port in Fabric.Port.iter() {
		let Some(Tech) = Selection.get(&Port.ID) else {
			return Err(format!("Weave_Missing_Port:{}", Port.ID));
		};

		if !Port.Techs.iter().any(|Item| Item == Tech) {
			return Err(format!("Weave_Unknown_Tech:{}:{}", Port.ID, Tech));
		}
	}

	for Wire in Fabric.Wire.iter() {
		if !Wire.Transports.iter().any(|Transport| {
			crate::Fabric::Legal::Fn(Fabric, &Wire.From, &Wire.To, Transport)
		}) {
			return Err(format!(
				"Weave_Illegal_Wire:{}->{}",

				Wire.From, Wire.To
			));
		}
	}

	Ok(crate::Weave::Struct { ID:ID.into(), Selection:Selection.clone() })
}

use bbtree::unsync::BBTreeMap;
