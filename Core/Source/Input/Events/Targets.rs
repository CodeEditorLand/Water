//! # Core::Input::Events::Targets: sorted target URLs from an events document
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> Vec<String>`: sorted, deduplicated non-empty target URLs
//!   from `targets` when present, else from `drained[].target`.
//! - `MUST` return a sorted, deduplicated list (mechanism: `BBTreeSet`).
//!
//! ## Limits
//!
//! - Reads only the `targets` and `drained[].target` keys; no other metadata.

/// Sorted, deduplicated target URLs from the events metadata.
pub fn Fn(Value:&Value) -> Vec<String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	if let Some(Targets) = Value.get("targets").and_then(Value::as_array) {
		for Item in Targets.iter() {
			if let Some(Text) = Item.as_str() {
				if !Text.is_empty() {
					Out.insert(Text.to_string());
				}
			}
		}
	}

	if Out.is_empty() {
		if let Some(Drained) = Value.get("drained").and_then(Value::as_array) {
			for Item in Drained.iter() {
				if let Some(Text) = Item.get("target").and_then(Value::as_str) {
					if !Text.is_empty() {
						Out.insert(Text.to_string());
					}
				}
			}
		}
	}

	Out.into_iter().collect()
}

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
