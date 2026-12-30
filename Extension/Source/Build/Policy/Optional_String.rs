//! # LibraryExtension::Build::Policy::Optional_String: Optional String
//!
//! ## Contract
//!
//! - Leaf `Optional_String` of `LibraryExtension::Build::Policy`; the parent
//!   router contract applies.

/// Reads an optional string field from a policy entry, rejecting non-strings.
pub(super) fn Fn(
	Object:&serde_json::Map<String, serde_json::Value>,

	Key:&str,

	Index:usize,
) -> Result<String, String> {

	match Object.get(Key) {
		Some(Value) => {
			Value.as_str().map(str::to_string).ok_or_else(|| {
				format!(
					"Policy_Invalid: surfaces[{Index}].{Key} is not a string"
				)
			})
		},

		None => Ok(String::new()),
	}
}
