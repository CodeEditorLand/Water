//! # Surface::Surface::Gates::Gate: schema naming gate
//!
//! ## Contract
//!
//! - `Fn(Map, Model, Artifact) -> Result<(), String>`: naming gate requiring
//!   the artifact to be an interface name, every map key a field name and every
//!   surface method a method name in the parsed schema.
//!
//! ## Limits
//!
//! - Reports every violation in one error; no early exit.

/// Naming gate: every emitted identifier (artifact/function name, map keys and
/// surface method names) must be present in the parsed schema.
///
/// # Errors
///
/// Returns `Naming gate refused: ...` listing every violation when the
/// artifact is not an interface name, a key is not a field name, or a surface
/// method is not a method name.
pub fn Fn(
	Map:&BBTreeMap<String, String>,

	Model:&Model,

	Artifact:&str,
) -> Result<(), String> {

	let Interfaces:BBTreeSet<&str> = Model
		.Interfaces
		.iter()
		.map(|Interface| Interface.Name.as_str())
		.collect();

	let Fields:BBTreeSet<&str> = Model
		.Interfaces
		.iter()
		.flat_map(|Interface| {
			Interface.Fields.iter().map(|Field| Field.Name.as_str())
		})
		.collect();

	let Methods:BBTreeSet<&str> = Model
		.Interfaces
		.iter()
		.flat_map(|Interface| {
			Interface.Methods.iter().map(|Method| Method.Name.as_str())
		})
		.chain(Model.Methods.iter().map(|Method| Method.Name.as_str()))
		.collect();

	let mut Violations:Vec<String> = Vec::new();

	if !Interfaces.contains(Artifact) {
		Violations.push(format!(
			"artifact identifier `{Artifact}` is not a schema interface name"
		));
	}

	for (Key, Surface) in Map.iter() {
		if !Fields.contains(Key.as_str()) {
			Violations
				.push(format!("map key `{Key}` is not a schema field name"));
		}

		let Method = Surface.rsplit('/').next().unwrap_or("");

		if !Methods.contains(Method) {
			Violations.push(format!(
				"surface `{Surface}` method `{Method}` is not a schema method \
				 name"
			));
		}
	}

	if Violations.is_empty() {
		Ok(())
	} else {
		Err(format!("Naming gate refused: {}", Violations.join("; ")))
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Schema::Schema::Shape::Model::Struct as Model;
