//! # Events::Record::Row::To_Value: row to wire object
//!
//! ## Contract
//!
//! - `Struct::To_Value(&self) -> serde_json::Value`: the wire object for this
//!   row with keys `Args`, `ArgsBytes`, `DurationMS`, `Error`, `Flow`, `PID`,
//!   `Port`, `Result`, `ResultBytes` and `Stack`.
//!
//! ## Limits
//!
//! - Emits every field verbatim; no sampling or truncation.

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
}

use super::Struct;
