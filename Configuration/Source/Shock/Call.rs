//! # Shock::Call: evaluate a function and call it with an argument
//!
//! ## What this is
//!
//! `Runtime.evaluate` (by value false) returns the function object; then
//! `Runtime.callFunctionOn` invokes it with `functionDeclaration`
//! (`Script::Call::Text`) and the argument value (`ProbePath`), returning the
//! result string. No JavaScript is built in Rust.
//!
//! ## What it refuses
//!
//! - `Inspector_Error`, `Exception`, `No_Response`.

use std::net::TcpStream;

/// Evaluates `Expression` to a function and calls it with `Argument`.
pub fn Fn(
	Stream:&mut TcpStream,

	Expression:&str,

	Argument:&str,
) -> Result<String, String> {
	crate::Shock::SendText::Fn(
		Stream,
		&serde_json::json!({
			"id": 1,
			"method": "Runtime.evaluate",
			"params": {
				"expression": Expression,
				"returnByValue": false,
				"awaitPromise": false
			}
		})
		.to_string(),
	)?;

	let mut ObjectId = String::new();

	for _ in 0..128 {
		if let Ok(Value) = serde_json::from_str::<serde_json::Value>(
			&crate::Shock::ReadText::Fn(Stream)?,
		) {
			if Value.get("id").and_then(|Item| Item.as_u64()) == Some(1) {
				if let Some(Error) = Value.get("error") {
					return Err(format!("Inspector_Error:{}", Error));
				}

				if let Some(Details) = Value.pointer("/result/exceptionDetails")
				{
					return Err(format!("Evaluate_Exception:{}", Details));
				}

				ObjectId = Value
					.pointer("/result/result/objectId")
					.and_then(|Item| Item.as_str())
					.unwrap_or("")
					.to_string();

				break;
			}
		}
	}

	if ObjectId.is_empty() {
		return Err("No_Object_Id".into());
	}

	crate::Shock::SendText::Fn(
		Stream,
		&serde_json::json!({
			"id": 2,
			"method": "Runtime.callFunctionOn",
			"params": {
				"objectId": ObjectId,
				"functionDeclaration": ::Script::Call::Text,
				"arguments": [ { "value": Argument } ],
				"returnByValue": true,
				"awaitPromise": false
			}
		})
		.to_string(),
	)?;

	for _ in 0..128 {
		if let Ok(Value) = serde_json::from_str::<serde_json::Value>(
			&crate::Shock::ReadText::Fn(Stream)?,
		) {
			if Value.get("id").and_then(|Item| Item.as_u64()) == Some(2) {
				if let Some(Error) = Value.get("error") {
					return Err(format!("Inspector_Error:{}", Error));
				}

				if let Some(Details) = Value.pointer("/result/exceptionDetails")
				{
					return Err(format!("Call_Exception:{}", Details));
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
