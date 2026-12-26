//! # Parity::Parity::Fn::Merge: Merge
//!
//! ## Contract
//!
//! - Leaf `Merge` of `Parity::Parity::Fn`; the parent router contract applies.

/// Merges the top-level object fields of `Fields` into `Target`.
pub(super) fn Fn(Target:&mut Value, Fields:&Value) {

	if let (Some(Object), Some(Source)) =
		(Target.as_object_mut(), Fields.as_object())

	{
		Object.extend(Source.clone());
	}
}

use serde_json::Value;
