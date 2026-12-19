//! # Shock::Evaluate: Runtime.evaluate over the socket
//!
//! ## What this is
//!
//! Sends `Runtime.evaluate` (`returnByValue`, no await) with `Id` and reads
//! frames until the response with that id; returns the value string.
//!
//! ## What it refuses
//!
//! - `Inspector_Error`, `Exception`, `No_Response`.

use std::net::TcpStream;

/// Evaluates `Expression` and returns the string value.
pub fn Fn(
	Stream:&mut TcpStream,

	Id:u64,

	Expression:&str,
) -> Result<String, String> {
	crate::Shock::SendText::Fn(
		Stream,
		&serde_json::json!({
			"id": Id,
			"method": "Runtime.evaluate",
			"params": {
				"awaitPromise": false,
				"expression": Expression,
				"returnByValue": true
			}
		})
		.to_string(),
	)?;

	for _ in 0..128 {
		if let Ok(Value) = serde_json::from_str::<serde_json::Value>(
			&crate::Shock::ReadText::Fn(Stream)?,
		) {
			if Value.get("id").and_then(|Item| Item.as_u64()) == Some(Id) {
				if let Some(Error) = Value.get("error") {
					return Err(format!("Inspector_Error:{}", Error));
				}

				if let Some(Details) = Value.pointer("/result/exceptionDetails")
				{
					return Err(format!("Exception:{}", Details));
				}

				return Ok(Value
					.pointer("/result/result/value")
					.and_then(|Item| Item.as_str())
					.unwrap_or("ok")
					.to_string());
			}
		}
	}

	Err("No_Response".into())
}
