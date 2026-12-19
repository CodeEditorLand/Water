//! # Shock::Evaluate: Runtime.evaluate over the socket
//!
//! ## What this is
//!
//! Sends `Runtime.evaluate` (`returnByValue`, no await) with `Id` through
//! `Shock::Request` and returns the value string.
//!
//! ## What it refuses
//!
//! - `Inspector_Error`, `Exception`, `No_Response`.

/// Evaluates `Expression` and returns the string value.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream,

	Id:u64,

	Expression:&str,
) -> Result<String, String> {
	let Value = crate::Shock::Request::Fn(
		Stream,
		Id,
		"Runtime.evaluate",
		serde_json::json!({
			"awaitPromise": false,
			"expression": Expression,
			"returnByValue": true
		}),
		"Exception",
	)
	.await?;

	Ok(Value
		.pointer("/result/result/value")
		.and_then(|Item| Item.as_str())
		.unwrap_or("ok")
		.to_string())
}
