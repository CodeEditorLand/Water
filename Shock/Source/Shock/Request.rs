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
//! - `Inspector_Error`, `<Exception>`, `No_Response`, `Timeout`.

/// Round-trip timeout for one request/response exchange.
const Timeout:std::time::Duration = std::time::Duration::from_secs(10);

/// Sends one CDP request and waits for its response value.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream,

	Id:u64,

	Method:&str,

	Params:serde_json::Value,

	Exception:&str,
) -> Result<serde_json::Value, String> {
	tokio::time::timeout(Timeout, async {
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

					if let Some(Details) =
						Value.pointer("/result/exceptionDetails")
					{
						return Err(format!("{}:{}", Exception, Details));
					}

					return Ok(Value);
				}
			}
		}

		Err("No_Response".into())
	})
	.await
	.map_err(|_| "Timeout".to_string())?
}

#[cfg(test)]
pub mod TestSupport {
	use futures_util::{SinkExt, StreamExt};
	use tokio_tungstenite::tungstenite::Message;

	/// Starts a one-connection WebSocket server that answers each client text
	/// frame with the next reply, returning the ws URL and the seen requests.
	pub async fn Serve(
		Replies:Vec<String>,
	) -> (String, tokio::task::JoinHandle<Vec<String>>) {
		let Listener =
			tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

		let Addr = Listener.local_addr().unwrap();

		let Handle = tokio::spawn(async move {
			let (Socket, _) = Listener.accept().await.unwrap();

			let mut Ws = tokio_tungstenite::accept_async(Socket).await.unwrap();

			let mut Seen:Vec<String> = Vec::new();

			for Reply in Replies {
				let Some(Ok(Message::Text(Text))) = Ws.next().await else {
					break;
				};

				Seen.push(Text.to_string());

				Ws.send(Message::Text(Reply.into())).await.unwrap();
			}

			let _ = Ws.close(None).await;

			Seen
		});

		(format!("ws://{}/", Addr), Handle)
	}
}

#[cfg(test)]
mod Tests {
	#[tokio::test]
	async fn Labels_Exception_Details() {
		let (URL, Server) = crate::Shock::Request::TestSupport::Serve(vec![
			r#"{"id":1,"result":{"exceptionDetails":{"text":"boom"}}}"#.into(),
		])
		.await;

		let mut Stream = crate::Shock::Connect::Fn(&URL).await.unwrap();

		let Error = crate::Shock::Request::Fn(
			&mut Stream,
			1,
			"Runtime.evaluate",
			serde_json::json!({}),
			"Evaluate_Exception",
		)
		.await
		.unwrap_err();

		assert!(
			Error.starts_with("Evaluate_Exception:"),
			"unexpected: {}",
			Error
		);

		let Seen = Server.await.unwrap();

		assert!(Seen[0].contains("\"method\":\"Runtime.evaluate\""));
	}

	#[tokio::test]
	async fn Labels_Inspector_Error() {
		let (URL, Server) = crate::Shock::Request::TestSupport::Serve(vec![
			r#"{"id":1,"error":{"message":"nope"}}"#.into(),
		])
		.await;

		let mut Stream = crate::Shock::Connect::Fn(&URL).await.unwrap();

		let Error = crate::Shock::Request::Fn(
			&mut Stream,
			1,
			"Runtime.evaluate",
			serde_json::json!({}),
			"Evaluate_Exception",
		)
		.await
		.unwrap_err();

		assert!(Error.starts_with("Inspector_Error:"), "unexpected: {}", Error);

		Server.await.unwrap();
	}
}
