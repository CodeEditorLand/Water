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
	let Request = serde_json::json!({
		"id": Id,
		"method": "Runtime.evaluate",
		"params": {
			"expression": Expression,
			"returnByValue": true,
			"awaitPromise": false
		}
	});

	crate::Shock::SendText::Fn(Stream, &Request.to_string())?;

	for _ in 0..128 {
		let Text = crate::Shock::ReadText::Fn(Stream)?;

		if let Ok(Value) = serde_json::from_str::<serde_json::Value>(&Text) {
			if Value.get("id").and_then(|Item| Item.as_u64()) == Some(Id) {
				if let Some(Error) = Value.get("error") {
					return Err(format!("Inspector_Error:{}", Error));
				}

				if let Some(Details) = Value.pointer("/result/exceptionDetails")
				{
					return Err(format!("Exception:{}", Details));
				}

				let Outcome = Value
					.pointer("/result/result/value")
					.and_then(|Item| Item.as_str())
					.unwrap_or("ok")
					.to_string();

				return Ok(Outcome);
			}
		}
	}

	Err("No_Response".into())
}
