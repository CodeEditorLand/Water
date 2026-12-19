//! # Shock::Request: one CDP request/response round-trip
//!
//! ## What this is
//!
//! Sends `{ id, method, params }` as a text frame and reads frames until the
//! response with that id: `error` becomes `Inspector_Error:<error>`,
//! `/result/exceptionDetails` becomes `<Exception>:<details>`, otherwise the
//! response value is returned.
//!
//! ## What it refuses
//!
//! - `Inspector_Error`, `<Exception>`, `No_Response`.

/// Sends one CDP request and waits for its response value.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream,

	Id:u64,

	Method:&str,

	Params:serde_json::Value,

	Exception:&str,
) -> Result<serde_json::Value, String> {
	crate::Shock::SendText::Fn(
		Stream,
		&serde_json::json!({
			"id": Id,
			"method": Method,
			"params": Params
		})
		.to_string(),
	)
	.await?;

	for _ in 0..128 {
		let Text = crate::Shock::ReadText::Fn(Stream).await?;

		if let Ok(Value) = Tabular::JSON::Parse(&Text) {
			if Value.get("id").and_then(|Item| Item.as_u64()) == Some(Id) {
				if let Some(Error) = Value.get("error") {
					return Err(format!("Inspector_Error:{}", Error));
				}

				if let Some(Details) = Value.pointer("/result/exceptionDetails") {
					return Err(format!("{}:{}", Exception, Details));
				}

				return Ok(Value);
			}
		}
	}

	Err("No_Response".into())
}
