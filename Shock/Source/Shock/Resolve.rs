//! # Shock::Resolve: target to webSocketDebuggerUrl
//!
//! ## Contract
//!
//! - `Fn(<Target>) -> Result<String, String>`: returns a `ws://` target unchanged;
//!   otherwise prefixes `http://` when needed, requests `<prefix>/json/list`
//!   with `reqwest` under the 5-second `Timeout`, and returns the first
//!   `webSocketDebuggerUrl` string in the JSON array.
//! - `MUST` derive the list URL from the target's own path prefix
//!   (`<prefix>/json/list`).
//! - Refuses an unparsable target, an unparsable or non-array response or an
//!   absent `webSocketDebuggerUrl` (`No_Inspector_URL`), a timeout (`Timeout`)
//!   and another request error (`connect:<error>`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only `ws://` is passed through; `wss://` is treated as an HTTP base.
//! - Only `http://` is recognized as an HTTP base; `https://` is not.
//! - Only the first item carrying a `webSocketDebuggerUrl` is used; later items
//!   are ignored.
//! - The HTTP response status is not checked; any parseable JSON body is
//!   accepted.

/// HTTP timeout for `/json/list`, so a black-holed inspector cannot stall a
/// batch.
const Timeout:std::time::Duration = std::time::Duration::from_secs(5);

/// Resolves a target (`host:port`, `http://...`, or `ws://...`) to a ws URL.
///
/// # Errors
///
/// Returns `No_Inspector_URL` when the target or response does not parse or no
/// `webSocketDebuggerUrl` exists, `Timeout` when the request times out, or
/// `connect:<error>` for another request failure.
pub async fn Fn(Target:&str) -> Result<String, String> {

	if Target.starts_with("ws://") {
		return Ok(Target.to_string());
	}

	let Base = if Target.starts_with("http://") {
		Target.to_string()
	} else {
		format!("http://{}", Target)
	};

	let Parsed =
		url::Url::parse(&Base).map_err(|_| "No_Inspector_URL".to_string())?;

	let Prefix = Parsed.path().trim_end_matches('/').to_string();

	let mut List = Parsed.clone();

	List.set_path(&format!("{}/json/list", Prefix));

	let Response = reqwest::Client::new()
		.get(List.as_str())
		.timeout(Timeout)
		.send()
		.await
		.map_err(|Error| {
			if Error.is_timeout() {
				"Timeout".to_string()
			} else {
				format!("connect:{}", Error)
			}
		})?;

	let Text = Response.text().await.map_err(|Error| {
		if Error.is_timeout() {
			"Timeout".to_string()
		} else {
			Error.to_string()
		}
	})?;

	let Value = Tabular::JSON::Parse(&Text)
		.map_err(|_| "No_Inspector_URL".to_string())?;

	let Items = Value.as_array().cloned().unwrap_or_default();

	for Item in Items.iter() {
		if let Some(URL) = Tabular::JSON::Str(Item, "webSocketDebuggerUrl") {
			return Ok(URL.to_string());
		}
	}

	Err("No_Inspector_URL".into())
}

/// Checks pass-through, refusals and `/json/list` resolution.
#[cfg(test)]
mod Tests {
	use tokio::io::{AsyncReadExt, AsyncWriteExt};

	/// Asserts a `ws://` target is returned unchanged.
	#[tokio::test]
	async fn Passes_Ws_Urls_Through() {
		let URL = "ws://127.0.0.1:9229/devtools/page/1";

		assert_eq!(crate::Shock::Resolve::Fn(URL).await.unwrap(), URL);
	}

	/// Asserts an unparsable target is refused with `No_Inspector_URL`.
	#[tokio::test]
	async fn Refuses_Unparsable_Target() {
		assert_eq!(
			crate::Shock::Resolve::Fn("http://[::1").await.unwrap_err(),

			"No_Inspector_URL"
		);
	}

	/// Asserts the debugger URL is read from `<prefix>/json/list`.
	#[tokio::test]
	async fn Resolves_WebSocket_Debugger_Url_From_JSON_List() {
		let Listener =
			tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

		let Addr = Listener.local_addr().unwrap();

		let Server = tokio::spawn(async move {
			let (mut Socket, _) = Listener.accept().await.unwrap();

			let mut Buffer = [0u8; 1024];

			let Read = Socket.read(&mut Buffer).await.unwrap();

			let Request = String::from_utf8_lossy(&Buffer[..Read]).to_string();

			let Body = r#"[{"id":"1","webSocketDebuggerUrl":"ws://127.0.0.1:9999/devtools/page/1"}]"#;

			let Response = format!(
				"HTTP/1.1 200 OK\r\nContent-Type: \
				 application/json\r\nContent-Length: {}\r\nConnection: \
				 close\r\n\r\n{}",
				Body.len(),

				Body
			);

			Socket.write_all(Response.as_bytes()).await.unwrap();

			Socket.shutdown().await.unwrap();

			Request
		});

		let URL = crate::Shock::Resolve::Fn(&format!("http://{}/prefix", Addr))
			.await
			.unwrap();

		assert_eq!(URL, "ws://127.0.0.1:9999/devtools/page/1");

		let Request = Server.await.unwrap();

		assert!(
			Request.starts_with("GET /prefix/json/list HTTP/1.1"),

			"unexpected request: {}",

			Request
		);
	}

	/// Asserts an empty JSON list is refused with `No_Inspector_URL`.
	#[tokio::test]
	async fn Refuses_JSON_List_Without_Debugger_Url() {
		let Listener =
			tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

		let Addr = Listener.local_addr().unwrap();

		let Server = tokio::spawn(async move {
			let (mut Socket, _) = Listener.accept().await.unwrap();

			let mut Buffer = [0u8; 1024];

			let _ = Socket.read(&mut Buffer).await.unwrap();

			let Body = "[]";

			let Response = format!(
				"HTTP/1.1 200 OK\r\nContent-Type: \
				 application/json\r\nContent-Length: {}\r\nConnection: \
				 close\r\n\r\n{}",
				Body.len(),

				Body
			);

			Socket.write_all(Response.as_bytes()).await.unwrap();

			Socket.shutdown().await.unwrap();
		});

		assert_eq!(
			crate::Shock::Resolve::Fn(&format!("http://{}", Addr))
				.await
				.unwrap_err(),

			"No_Inspector_URL"
		);

		Server.await.unwrap();
	}
}
