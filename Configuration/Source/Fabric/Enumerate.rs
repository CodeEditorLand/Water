//! # Fabric::Enumerate: validate a technology selection into a weave
//!
//! ## What this is
//!
//! A weave is legal iff it selects exactly one technology per port, every
//! selected technology is in that port's `Techs`, and every wire has at least
//! one transport shared by both endpoints. This is the backtracking SAT check
//! of the spec, reduced to one candidate selection per call.
//!
//! ## What it refuses
//!
//! - `Weave_Missing_Port`, `Weave_Unknown_Tech`, `Weave_Illegal_Wire`.

use std::collections::BTreeMap;

/// Validates `Selection` against `Fabric` and returns the weave.
pub fn Fn(
	Fabric:&crate::Fabric::Struct,

	ID:&str,

	Selection:&BTreeMap<String, String>,
) -> Result<crate::Weave::Struct, String> {
	for Port in Fabric.Ports.iter() {
		let Some(Tech) = Selection.get(&Port.ID) else {
			return Err(format!("Weave_Missing_Port:{}", Port.ID));
		};

		if !Port.Techs.iter().any(|Item| Item == Tech) {
			return Err(format!("Weave_Unknown_Tech:{}:{}", Port.ID, Tech));
		}
	}

	for Wire in Fabric.Wires.iter() {
		let Shared = Wire.Transports.iter().any(|Transport| {
			crate::Fabric::Legal::Fn(Fabric, &Wire.From, &Wire.To, Transport)
		});

		if !Shared {
			return Err(format!(
				"Weave_Illegal_Wire:{}->{}",
				Wire.From, Wire.To
			));
		}
	}

	Ok(crate::Weave::Struct { ID:ID.into(), Selection:Selection.clone() })
}
