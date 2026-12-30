//! # LibraryExtension::Build::Policy::Parse_Policy: Parse Policy
//!
//! ## Contract
//!
//! - Leaf `Parse_Policy` of `LibraryExtension::Build::Policy`; the parent
//!   router contract applies.

/// Parses `Policy.json` text into validated surface rows.
///
/// # Errors
///
/// Returns `Policy_Invalid: <reason>` when the text is not JSON, the
/// `surfaces` array is missing, an entry is not an object, `Surface` is
/// missing or empty, a field has the wrong type, or `Strategy` is not one of
/// `Fuzz`, `Mock`, `Sandbox`, `Skip`.
pub fn Fn(Text:&str) -> Result<Vec<Policy_Surface>, String> {

	let Value:serde_json::Value = serde_json::from_str(Text)
		.map_err(|Error| format!("Policy_Invalid: {Error}"))?;

	let Surfaces = Value
		.get("surfaces")
		.and_then(|Each| Each.as_array())
		.ok_or_else(|| "Policy_Invalid: missing surfaces array".to_string())?;

	let mut Out:Vec<Policy_Surface> = Vec::with_capacity(Surfaces.len());

	for (Index, Entry) in Surfaces.iter().enumerate() {
		let Object = Entry.as_object().ok_or_else(|| {
			format!("Policy_Invalid: surfaces[{Index}] is not an object")
		})?;

		let Surface = Object
			.get("Surface")
			.and_then(|Each| Each.as_str())
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				format!("Policy_Invalid: surfaces[{Index}].Surface missing")
			})?
			.to_string();

		let Effect = Optional_String::Fn(Object, "Effect", Index)?;

		let Skip_Raw = match Object.get("Skip") {
			Some(Value) => {
				Some(Value.as_bool().ok_or_else(|| {
					format!(
						"Policy_Invalid: surfaces[{Index}].Skip is not a \
						 boolean"
					)
				})?)
			},

			None => None,
		};

		let Strategy_Given = Optional_String::Fn(Object, "Strategy", Index)?;

		// Backwards compatibility: a policy without `Strategy` derives it
		// from the legacy `Skip` flag.
		let Strategy = if Strategy_Given.is_empty() {
			if Skip_Raw.unwrap_or(false) {
				"Skip".to_string()
			} else {
				"Fuzz".to_string()
			}
		} else {
			match Strategy_Given.as_str() {
				"Fuzz" | "Mock" | "Sandbox" | "Skip" => Strategy_Given,

				Other => {
					return Err(format!(
						"Policy_Invalid: surfaces[{Index}].Strategy is not \
						 one of Fuzz, Mock, Sandbox, Skip: {Other}"
					));
				},
			}
		};

		let Skip = Skip_Raw.unwrap_or(false) || Strategy == "Skip";

		let Reason = Optional_String::Fn(Object, "Reason", Index)?;

		Out.push(Policy_Surface {
			Surface,
			Effect,
			Strategy,
			Skip,
			Reason,
			Channel:Optional_String::Fn(Object, "Channel", Index)?,
		});
	}

	Ok(Out)
}

use super::{
	super::Policy::Policy_Surface::Struct as Policy_Surface,
	Optional_String,
};
