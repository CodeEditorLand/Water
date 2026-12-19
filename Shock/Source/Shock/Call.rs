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
//! - `Inspector_Error`, `Evaluate_Exception` (first step),
//!   `Call_Exception` (second step), `No_Object_Id`, `No_Response`,
//!   `Timeout`.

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

#[cfg(test)]
mod Tests {
	#[tokio::test]
	async fn Passes_Argument_And_Labels_Call_Exception() {
		let (URL, Server) = crate::Shock::Request::TestSupport::Serve(vec![
			r#"{"id":1,"result":{"result":{"objectId":"obj-1"}}}"#.into(),
			r#"{"id":2,"result":{"exceptionDetails":{"text":"boom"}}}"#.into(),
		])
		.await;

		let mut Stream = crate::Shock::Connect::Fn(&URL).await.unwrap();

		let Error = crate::Shock::Call::Fn(&mut Stream, "function(Probe){}", "/tmp/probe.node")
			.await
			.unwrap_err();

		assert!(
			Error.starts_with("Call_Exception:"),
			"unexpected: {}",
			Error
		);

		let Seen = Server.await.unwrap();

		let Second = Tabular::JSON::Parse(&Seen[1]).unwrap();

		assert_eq!(
			Second
				.pointer("/params/arguments/0/value")
				.and_then(|Item| Item.as_str()),
			Some("/tmp/probe.node")
		);

		assert_eq!(
			Second.pointer("/params/objectId").and_then(|Item| Item.as_str()),
			Some("obj-1")
		);

		assert_eq!(
			Second
				.pointer("/params/functionDeclaration")
				.and_then(|Item| Item.as_str()),
			Some(Script::Call::Text)
		);
	}
}
