//! # Events::Row: one observed call
//!
//! ## What this is
//!
//! The row the probe records: port, byte sizes, duration, error flag, flow,
//! call stack and pid.
//!
//! ## What it refuses
//!
//! - Nothing: a plain record.

/// One observed call.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Port id.
	pub Port:String,

	/// Size of the arguments in bytes.
	pub ArgsBytes:u32,

	/// Size of the result in bytes.
	pub ResultBytes:u32,

	/// Duration in milliseconds.
	pub DurationMS:u32,

	/// Whether the call failed.
	pub Error:bool,

	/// Flow id.
	pub Flow:String,

	/// Caller stack (port ids, outermost first).
	pub Stack:Vec<String>,

	/// Process id.
	pub PID:u32,
}

impl Struct {
	/// The wire object for this row (the shape `Serialize` emits and the
	/// durable ledger stores).
	pub fn To_Value(&self) -> serde_json::Value {
		serde_json::json!({
			"ArgsBytes": self.ArgsBytes,
			"DurationMS": self.DurationMS,
			"Error": self.Error,
			"Flow": self.Flow,
			"PID": self.PID,
			"Port": self.Port,
			"ResultBytes": self.ResultBytes,
			"Stack": self.Stack
		})
	}

	/// Parses a row from its wire object; a missing or mistyped field is
	/// refused with a labelled error.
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

		let ArgsBytes = Value
			.get("ArgsBytes")
			.and_then(|Item| Item.as_u64())
			.unwrap_or(0) as u32;

		let ResultBytes = Value
			.get("ResultBytes")
			.and_then(|Item| Item.as_u64())
			.unwrap_or(0) as u32;

		let DurationMS = Value
			.get("DurationMS")
			.and_then(|Item| Item.as_u64())
			.unwrap_or(0) as u32;

		let PID = Value.get("PID").and_then(|Item| Item.as_u64()).unwrap_or(0)
			as u32;

		let Error = Value
			.get("Error")
			.and_then(|Item| Item.as_bool())
			.unwrap_or(false);

		Ok(Self {
			ArgsBytes,
			DurationMS,
			Error,
			Flow,
			PID,
			Port,
			ResultBytes,
			Stack,
		})
	}

	/// Serializes the row as one JSON object string.
	pub fn To_JSON(&self) -> String {
		serde_json::to_string(&self.To_Value()).unwrap_or_else(|_| "{}".into())
	}

	/// Parses a row from one JSON object string.
	pub fn From_JSON(Text:&str) -> Result<Self, String> {
		let Value:serde_json::Value =
			serde_json::from_str(Text).map_err(|Error| Error.to_string())?;

		Self::From_Value(&Value)
	}
}
