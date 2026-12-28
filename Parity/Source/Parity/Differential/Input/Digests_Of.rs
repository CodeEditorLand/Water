//! # Parity::Parity::Differential::Input::Digests_Of: Digests Of
//!
//! ## Contract
//!
//! - Leaf `Digests_Of` of `Parity::Parity::Differential::Input`; the parent
//!   router contract applies.

/// SHA-256 digests of the present differential inputs and canonical cases.
pub(in crate::Parity::Comparison::Differential) fn Fn(
	WaterDir:&Path,

	Events:&Path,

	Cases:&[Value],
) -> Result<Value, String> {

	let mut Digests:BBTreeMap<String, String> = BBTreeMap::new();

	let Relative = Events
		.strip_prefix(WaterDir)
		.map(|Item| Hosted::Path::Slash::Fn(&Item.to_string_lossy()))
		.unwrap_or_else(|_| Events.to_string_lossy().to_string());

	Digests.insert(Relative, Hosted::Digest::File::Fn(Events)?);

	Digests.insert(
		"cases".to_string(),

		Hosted::Digest::Bytes::Fn(
			serde_json::to_string(Cases)
				.map_err(|Error| Error.to_string())?
				.as_bytes(),
		),
	);

	for (Key, Name) in [
		("Policy.json", "Policy.json"),

		("Parity.json", "Parity.json"),

		(
			"overrideSurfaces",

			"Mountain/Configuration/Override/Water/Surfaces.rs",
		),

		("surfaces", "Mountain/Configuration/Generated/Water/Surfaces.rs"),
	] {
		let Path = WaterDir.join(Name);

		if Path.is_file() {
			Digests.insert(Key.to_string(), Hosted::Digest::File::Fn(&Path)?);
		}
	}

	serde_json::to_value(Digests).map_err(|Error| Error.to_string())
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use serde_json::Value;
