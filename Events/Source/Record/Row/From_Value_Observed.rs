//! # Events::Record::Row::From_Value_Observed: observed-event row parser
//!
//! ## Contract
//!
//! - `Struct::From_Value_Observed(Value) -> Result<Self, String>`: reads a row
//!   with optional `Port` (missing defaults to empty) and strict `Port`/`Stack`
//!   types for observed-event consumers; every other field falls back to its
//!   default.
//! - Refuses a non-object row (`Row_Not_Object`), non-string `Port`
//!   (`Row_Port_Not_String`) and non-array/non-null `Stack`
//!   (`Row_Stack_Not_Array`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Delegates the field defaults to `Struct::From_Value`.

impl Struct {

	/// Parses a row for observed-event consumers: `Port` is optional (missing
	/// defaults to empty) but must be a string when present, and `Stack` must
	/// be an array or null when present; every other field falls back to its
	/// default.
	///
	/// # Errors
	///
	/// Returns `Row_Not_Object` when the value is not an object,
	/// `Row_Port_Not_String` when `Port` is present but not a string, or
	/// `Row_Stack_Not_Array` when `Stack` is present but neither an array nor
	/// null.
	pub fn From_Value_Observed(
		Value:&serde_json::Value,
	) -> Result<Self, String> {
		let Object =
			Value.as_object().ok_or_else(|| "Row_Not_Object".to_string())?;

		match Object.get("Port") {
			Some(serde_json::Value::String(_)) | None => {},

			Some(_) => return Err("Row_Port_Not_String".to_string()),
		}

		match Object.get("Stack") {
			Some(serde_json::Value::Array(_))

			| Some(serde_json::Value::Null)

			| None => {},

			Some(_) => return Err("Row_Stack_Not_Array".to_string()),
		}

		if Object.contains_key("Port") {
			return Self::From_Value(Value);
		}

		let mut Owned = Object.clone();

		Owned.insert(
			"Port".to_string(),

			serde_json::Value::String(String::new()),
		);

		Self::From_Value(&serde_json::Value::Object(Owned))
	}
}

use super::Struct;
