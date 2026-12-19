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

/// Evaluates `Expression` to a function and calls it with `Argument`.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream,

	Expression:&str,

	Argument:&str,
) -> Result<String, String> {
	let First = crate::Shock::Request::Fn(
		Stream,
		1,
		"Runtime.evaluate",
		serde_json::json!({
			"awaitPromise": false,
			"expression": Expression,
			"returnByValue": false
		}),
		"Evaluate_Exception",
	)
	.await?;

	let ObjectId = First
		.pointer("/result/result/objectId")
		.and_then(|Item| Item.as_str())
		.unwrap_or("")
		.to_string();

	if ObjectId.is_empty() {
		return Err("No_Object_Id".into());
	}

	let Second = crate::Shock::Request::Fn(
		Stream,
		2,
		"Runtime.callFunctionOn",
		serde_json::json!({
			"arguments": [ { "value": Argument } ],
			"awaitPromise": false,
			"functionDeclaration": Script::Call::Text,
			"objectId": ObjectId,
			"returnByValue": true
		}),
		"Call_Exception",
	)
	.await?;

	Ok(Second
		.pointer("/result/result/value")
		.and_then(|Item| Item.as_str())
		.unwrap_or("ok")
		.to_string())
}
