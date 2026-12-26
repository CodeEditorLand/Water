//! # Coverage::Coverage::Port::Proxy_Order_Of: protocol proxy order
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Vec<String>`: reads `<WaterDir>/Protocol.json`
//!   `proxyOrder` in `MainContext` order.
//!
//! ## Limits
//!
//! - A missing or malformed `Protocol.json` yields an empty list.

/// Reads `<WaterDir>/Protocol.json` `proxyOrder` in `MainContext` order.
pub fn Fn(WaterDir:&Path) -> Vec<String> {

	let Path = WaterDir.join("Protocol.json");

	let Ok(Text) = Hosted::File::Read::Fn(&Path) else {
		return Vec::new();
	};

	let Ok(Value) = Hosted::JSON::Parse::Fn(&Text) else {
		return Vec::new();
	};

	Value
		.get("proxyOrder")
		.and_then(|Item| Item.as_array())
		.map(|List| {
			List.iter()
				.filter_map(|Item| Item.as_str().map(String::from))
				.collect()
		})
		.unwrap_or_default()
}

use std::path::Path;
