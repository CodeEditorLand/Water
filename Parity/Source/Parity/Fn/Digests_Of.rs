//! # Parity::Parity::Fn::Digests_Of: Digests Of
//!
//! ## Contract
//!
//! - Leaf `Digests_Of` of `Parity::Parity::Fn`; the parent router contract
//!   applies.

/// Digests of the present inputs: schema, dictionary, optional map/reverse/
/// coverage ledgers, and the resolved events file.
pub(super) fn Fn(WaterDir:&Path, Events:&Path) -> Result<Value, String> {

	let mut Digests:BBTreeMap<String, String> = BBTreeMap::new();

	for Name in ["Schema.json", "Dictionary.json"] {
		Digests.insert(
			Name.to_string(),

			Hosted::Digest::File::Fn(&WaterDir.join(Name))?,
		);
	}

	for Name in [
		"Map/Mountain.json",

		"maps/Mountain.json",

		"Policy.json",

		"Reverse.json",

		"Coverage.json",
	] {
		let Path = WaterDir.join(Name);

		if Path.is_file() {
			Digests.insert(Name.to_string(), Hosted::Digest::File::Fn(&Path)?);
		}
	}

	let Relative = Events
		.strip_prefix(WaterDir)
		.map(|Item| Hosted::Path::Slash::Fn(&Item.to_string_lossy()))
		.unwrap_or_else(|_| Events.to_string_lossy().to_string());

	Digests.insert(Relative, Hosted::Digest::File::Fn(Events)?);

	serde_json::to_value(Digests).map_err(|Error| Error.to_string())
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use serde_json::Value;
