//! # Shock::Probe::Evaluate: Runtime.evaluate over the socket
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <ID>, <Expression>) -> Result<String, String>`: sends
//!   `Runtime.evaluate` with `returnByValue: true`, `awaitPromise: false` and
//!   the given `ID` through `Request::Fn`, and returns the value string.
//! - Refuses an inspector error, an evaluation exception, a missing response or
//!   a timeout (`Inspector_Error`, `Evaluate_Exception`, `No_Response`,
//!   `Timeout`; mechanism: `Result`).
//!
//! ## Limits
//!
//! - Returns `"ok"` when the result carries no string value.
//! - Evaluation is not awaited; a promise result is not unwrapped.

/// Evaluates `Expression` and returns the string value.
///
/// # Errors
///
/// Returns an `Err` on an inspector error, an evaluation exception, a missing
/// response or a timeout.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream::Type,

	ID:u64,

	Expression:&str,
) -> Result<String, String> {

	let Value = crate::Shock::Request::Fn(
		Stream,

		ID,

		"Runtime.evaluate",

		serde_json::json!({
			"awaitPromise": false,
			"expression": Expression,
			"returnByValue": true
		}),

		"Evaluate_Exception",
	)
	.await?;

	Ok(Value
		.pointer("/result/result/value")
		.and_then(|Item| Item.as_str())
		.unwrap_or("ok")
		.to_string())
}

/// Checks that evaluation failures are labelled `Evaluate_Exception`.
#[cfg(test)]
mod Tests {
	/// Asserts an evaluation exception is refused with the
	/// `Evaluate_Exception:` prefix.
	#[tokio::test]
	async fn Uses_Evaluate_Exception_Label() {
		let (URL, Server) = crate::Shock::Request::TestSupport::Serve(vec![
			r#"{"id":1,"result":{"exceptionDetails":{"text":"boom"}}}"#.into(),
		])
		.await;

		let mut Stream = crate::Shock::Connect::Fn(&URL).await.unwrap();

		let Error = crate::Shock::Evaluate::Fn(&mut Stream, 1, "throw 1")
			.await
			.unwrap_err();

		assert!(
			Error.starts_with("Evaluate_Exception:"),

			"unexpected: {}",

			Error
		);

		Server.await.unwrap();
	}
}
