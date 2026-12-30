//! # Events::Record::Row::From_Value: wire object to row
//!
//! ## Contract
//!
//! - `Struct::From_Value(Value) -> Result<Self, String>`: reads the wire
//!   object; `Flow`/`Args`/`Result` default to empty, `Stack` keeps only its
//!   string items, `ArgsBytes`/`ResultBytes`/`DurationMS`/`PID` default to `0`
//!   and `Error` to `false`.
//! - Refuses `From_Value` when `Port` is missing or not a string
//!   (`Row_Port_Missing`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Every field except `Port` defaults; a mistyped field is not reported.
//! - Numeric fields are `u64`; a JSON value above `u64::MAX` or not an unsigned
//!   integer defaults to `0`.
//! - `Stack` drops non-string items without notice.

impl Struct {

	/// Parses a row from its wire object; only a missing or mistyped `Port`
	/// is refused (`Row_Port_Missing`), every other field falls back to its
	/// default.
	///
	/// # Errors
	///
	/// Returns `Row_Port_Missing` when `Port` is absent or not a string.
	pub fn From_Value(Value:&serde_json::Value) -> Result<Self, String> {
		let Port = Value
			.get("Port")
			.and_then(|Item| Item.as_str())
			.ok_or_else(|| "Row_Port_Missing".to_string())?
			.to_string();

		let Flow = Value
			.get("Flow")
			.and_then(|Item| Item.as_str())
			.unwrap_or("")
			.to_string();

		let Stack = Value
			.get("Stack")
			.and_then(|Item| Item.as_array())
			.map(|Items| {
				Items
					.iter()
					.filter_map(|Item| Item.as_str().map(String::from))
					.collect()
			})
			.unwrap_or_default();

		let ArgsBytes =
			Value.get("ArgsBytes").and_then(|Item| Item.as_u64()).unwrap_or(0);

		let ResultBytes = Value
			.get("ResultBytes")
			.and_then(|Item| Item.as_u64())
			.unwrap_or(0);

		let DurationMS =
			Value.get("DurationMS").and_then(|Item| Item.as_u64()).unwrap_or(0);

		let PID = Value.get("PID").and_then(|Item| Item.as_u64()).unwrap_or(0);

		let Args = Value
			.get("Args")
			.and_then(|Item| Item.as_str())
			.unwrap_or("")
			.to_string();

		let Result = Value
			.get("Result")
			.and_then(|Item| Item.as_str())
			.unwrap_or("")
			.to_string();

		Ok(Self {
			Args,
			ArgsBytes,
			DurationMS,
			Error:Value
				.get("Error")
				.and_then(|Item| Item.as_bool())
				.unwrap_or(false),
			Flow,
			PID,
			Port,
			Result,
			ResultBytes,
			Stack,
		})
	}
}

use super::Struct;
