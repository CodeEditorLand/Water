//! # Shock::Evaluate: Runtime.evaluate over the socket
//!
//! ## What this is
//!
//! Sends `Runtime.evaluate` (`returnByValue`, no await) with `Id` through
//! `Shock::Request` and returns the value string.
//!
//! ## What it refuses
//!
//! - `Inspector_Error`, `Evaluate_Exception`, `No_Response`, `Timeout`.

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
		"Evaluate_Exception",
	)
	.await?;

	Ok(Value
		.pointer("/result/result/value")
		.and_then(|Item| Item.as_str())
		.unwrap_or("ok")
		.to_string())
}

#[cfg(test)]
mod Tests {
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
