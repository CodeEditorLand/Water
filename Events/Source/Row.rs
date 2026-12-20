//! # Events::Row: one observed call
//!
//! ## Contract
//!
//! - `Struct` is one observed call: `Port`, `ArgsBytes`, `ResultBytes`,
//!   `DurationMS`, `Error`, `Flow`, the caller `Stack`, `PID`, and the bounded
//!   `Args`/`Result` text samples for parity replay.
//! - `To_Value(&self) -> serde_json::Value`: the wire object with keys `Args`,
//!   `ArgsBytes`, `DurationMS`, `Error`, `Flow`, `PID`, `Port`, `Result`,
//!   `ResultBytes` and `Stack`.
//! - `From_Value(&Value) -> Result<Self, String>`: reads that wire object;
//!   `Flow`/`Args`/`Result` default to empty, `Stack` keeps only its string
//!   items, `ArgsBytes`/`ResultBytes`/`DurationMS`/`PID` default to `0` and
//!   `Error` to `false`.
//! - `To_JSON(&self) -> String`: one JSON object string, `{}` when the
//!   serializer fails.
//! - `From_Value_Observed(&Value) -> Result<Self, String>`: reads a row with
//!   optional `Port` (missing defaults to empty) and strict `Port`/`Stack`
//!   types for observed-event consumers; refuses a non-object row
//!   (`Row_Not_Object`), non-string `Port` (`Row_Port_Not_String`) and
//!   non-array/non-null `Stack` (`Row_Stack_Not_Array`).
//! - `From_JSON(Text:&str) -> Result<Self, String>`: parses one JSON object
//!   string and reads it through `From_Value`.
//! - Refuses `From_Value` when `Port` is missing or not a string
//!   (`Row_Port_Missing`), and `From_JSON` when the text is not JSON
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `From_Value` defaults every field except `Port`; a mistyped field is not
//!   reported.
//! - The numeric fields are `u64`; a JSON value above `u64::MAX` or not an
//!   unsigned integer defaults to `0`.
//! - `Stack` drops non-string items without notice.

/// One observed call.
#[derive(Clone, Debug)]
pub struct Struct {

	/// Port id.
	pub Port:String,

	/// Size of the arguments in bytes.
	pub ArgsBytes:u64,

	/// Size of the result in bytes.
	pub ResultBytes:u64,

	/// Duration in milliseconds.
	pub DurationMS:u64,

	/// Whether the call failed.
	pub Error:bool,

	/// Flow id.
	pub Flow:String,

	/// Caller stack (port ids, outermost first).
	pub Stack:Vec<String>,

	/// Process id.
	pub PID:u64,

	/// Bounded JSON text sample of the arguments (empty when not sampled).
	pub Args:String,

	/// Bounded JSON text sample of the result (empty when not sampled).
	pub Result:String,
}

impl Struct {

	/// The wire object for this row (the shape `Serialize` emits and the
	/// durable ledger stores).
	pub fn To_Value(&self) -> serde_json::Value {
		serde_json::json!({
			"Args": self.Args,
			"ArgsBytes": self.ArgsBytes,
			"DurationMS": self.DurationMS,
			"Error": self.Error,
			"Flow": self.Flow,
			"PID": self.PID,
			"Port": self.Port,
			"Result": self.Result,
			"ResultBytes": self.ResultBytes,
			"Stack": self.Stack
		})
	}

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

		let Error =
			Value.get("Error").and_then(|Item| Item.as_bool()).unwrap_or(false);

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
			Error,
			Flow,
			PID,
			Port,
			Result,
			ResultBytes,
			Stack,
		})
	}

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

	/// Serializes the row as one JSON object string; `{}` if serialization
	/// fails.
	pub fn To_JSON(&self) -> String {
		serde_json::to_string(&self.To_Value()).unwrap_or_else(|_| "{}".into())
	}

	/// Parses a row from one JSON object string.
	///
	/// # Errors
	///
	/// Returns the `serde_json` parse error text when `Text` is not JSON, or
	/// `Row_Port_Missing` from `From_Value`.
	pub fn From_JSON(Text:&str) -> Result<Self, String> {
		let Value:serde_json::Value =
			serde_json::from_str(Text).map_err(|Error| Error.to_string())?;

		Self::From_Value(&Value)
	}
}
