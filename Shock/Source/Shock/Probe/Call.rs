//! # Shock::Probe::Call: evaluate a function and call it with an argument
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Expression>, <Argument>) -> Result<String, String>`:
//!   evaluates `Expression` with `Runtime.evaluate` (`returnByValue: false`) to
//!   obtain a function object, then invokes it with `Runtime.callFunctionOn`,
//!   `functionDeclaration` `Script::Call::Text` and the `Argument` value,
//!   returning the result string.
//! - `MUST` build no JavaScript in Rust: both steps send the compiled script
//!   text and the caller's expression verbatim.
//! - Refuses a missing object id (`No_Object_ID`), an inspector error, an
//!   evaluation exception (`Evaluate_Exception`) or call exception
//!   (`Call_Exception`), a missing response or a timeout (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Returns `"ok"` when the call result carries no string value.
//! - Uses request ids `1` and `2` for the two steps.

/// Evaluates `Expression` to a function and calls it with `Argument`.
///
/// # Errors
///
/// Returns an `Err` when the first evaluation yields no object id, on an
/// inspector error, on an evaluation or call exception, on a missing response,
/// or on a timeout.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream::Type,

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

	let ObjectID = First
		.pointer("/result/result/objectId")
		.and_then(|Item| Item.as_str())
		.unwrap_or("")
		.to_string();

	if ObjectID.is_empty() {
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
			"objectId": ObjectID,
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

/// Checks that the second step passes the argument and labels call
/// exceptions.
#[cfg(test)]
mod Tests {
	/// Asserts `Runtime.callFunctionOn` receives the argument, object id and
	/// script, and a call exception is refused with `Call_Exception:`.
	#[tokio::test]
	async fn Passes_Argument_And_Labels_Call_Exception() {
		let (URL, Server) = crate::Shock::Request::TestSupport::Serve(vec![
			r#"{"id":1,"result":{"result":{"objectId":"obj-1"}}}"#.into(),

			r#"{"id":2,"result":{"exceptionDetails":{"text":"boom"}}}"#.into(),
		])
		.await;

		let mut Stream = crate::Shock::Connect::Fn(&URL).await.unwrap();

		let Error = crate::Shock::Call::Fn(
			&mut Stream,

			"function(Probe){}",

			"/tmp/probe.node",
		)
		.await
		.unwrap_err();

		assert!(Error.starts_with("Call_Exception:"), "unexpected: {}", Error);

		let Seen = Server.await.unwrap();

		let Second =
			Tabular::Record::JSON::Decode::Parse::Fn(&Seen[1]).unwrap();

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
