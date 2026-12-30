//! # Harness::Harness::Output::Events::Normalize_Row: Normalize Row
//!
//! ## Contract
//!
//! - Leaf `Normalize_Row` of `Harness::Harness::Output::Events`; the parent
//!   router contract applies.

/// Rewrites a row-shaped object through the wire `Row::Struct` conversion so
/// drained and store-exported events share the same keys.
pub(in crate::Harness::Output::Events) fn Fn(Value:Value) -> Value {

	if Hosted::JSON::Field::Str::Fn(&Value, "Port").is_some() {
		if let Ok(Row) = Events::Record::Row::Struct::From_Value(&Value) {
			return Row.To_Value();
		}
	}

	Value
}

use serde_json::Value;
