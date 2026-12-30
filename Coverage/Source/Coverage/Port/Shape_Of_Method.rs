//! # Coverage::Coverage::Port::Shape_Of_Method: method -> shapes map
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> BBTreeMap<String, Vec<String>>`: reads
//!   `<WaterDir>/Protocol.json` `shapeMethods` as method -> shapes.
//!
//! ## Limits
//!
//! - A missing or malformed `Protocol.json` yields an empty map.

/// Reads `<WaterDir>/Protocol.json` `shapeMethods` as method -> shapes.
pub fn Fn(WaterDir:&Path) -> BBTreeMap<String, Vec<String>> {

	let mut Out:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let Path = WaterDir.join("Protocol.json");

	let Ok(Text) = Hosted::File::Read::Fn(&Path) else {
		return Out;
	};

	let Ok(Value) = Hosted::JSON::Parse::Fn(&Text) else {
		return Out;
	};

	let Some(Map) = Value.get("shapeMethods").and_then(|Item| Item.as_object())

	else {
		return Out;
	};

	for (Shape, Methods) in Map.iter() {
		let Some(List) = Methods.as_array() else {
			continue;
		};

		for Method in List.iter().filter_map(|Item| Item.as_str()) {
			Out.entry(Method.to_string()).or_default().push(Shape.clone());
		}
	}

	Out
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
