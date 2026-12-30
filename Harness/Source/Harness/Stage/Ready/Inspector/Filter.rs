//! # Harness::Harness::Stage::Ready::Inspector::Filter: Filter
//!
//! ## Contract
//!
//! - Leaf `Filter` of `Harness::Harness::Stage::Ready::Inspector`; the parent
//!   router contract applies.

/// Keeps only `node` targets with a non-empty `webSocketDebuggerUrl`,
/// de-duplicated in response order.
pub fn Fn(Value:&Value) -> Vec<String> {

	let Some(Items) = Value.as_array() else {
		return Vec::new();
	};

	let mut Out:Vec<String> = Vec::new();

	for Item in Items {
		if let Some(Type) = Item.get("type").and_then(Value::as_str) {
			if !Type.is_empty() && Type != "node" {
				continue;
			}
		}

		let Some(URL) =
			Item.get("webSocketDebuggerUrl").and_then(Value::as_str)

		else {
			continue;
		};

		if URL.is_empty() || Out.iter().any(|Existing| Existing == URL) {
			continue;
		}

		Out.push(URL.to_string());
	}

	Out
}

use serde_json::Value;
