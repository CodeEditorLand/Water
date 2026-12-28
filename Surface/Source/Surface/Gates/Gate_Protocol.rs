//! # Surface::Surface::Gates::Gate_Protocol: protocol shape naming gate
//!
//! ## Contract
//!
//! - `Fn(Map, ShapeMethods, Shape) -> Result<(), String>`: naming gate
//!   requiring every method to be an exact `$` method of the named shape in the
//!   parsed `extHost.protocol.ts` inventory.
//!
//! ## Limits
//!
//! - Reports every violation in one error; no early exit.

/// Naming gate: every method must be an exact `$` method of `Shape` in the
/// parsed `extHost.protocol.ts` inventory.
///
/// # Errors
///
/// Returns `Naming gate refused: ...` listing every violation when the shape
/// is absent or a mapped method is not an exact shape method.
pub fn Fn(
	Map:&BBTreeMap<String, String>,

	Shape_Methods:&BBTreeMap<String, Vec<String>>,

	Shape:&str,
) -> Result<(), String> {

	let Some(Exact) = Shape_Methods.get(Shape) else {
		return Err(format!(
			"Naming gate refused: shape `{Shape}` is not in extHost.protocol.ts"
		));
	};

	let mut Violations:Vec<String> = Vec::new();

	for (Key, Method) in Map.iter() {
		if !Exact.iter().any(|Name| Name == Method) {
			Violations.push(format!(
				"method `{Method}` for `{Key}` is not an exact `{Shape}` method"
			));
		}
	}

	if Violations.is_empty() {
		Ok(())
	} else {
		Err(format!("Naming gate refused: {}", Violations.join("; ")))
	}
}

use bbtree::unsync::BBTreeMap;
