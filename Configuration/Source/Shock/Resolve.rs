//! # Shock::Resolve: target to webSocketDebuggerUrl
//!
//! ## What this is
//!
//! A `ws://` target passes through; otherwise `GET /json/list` over HTTP with
//! `reqwest` and read `webSocketDebuggerUrl` out of the JSON response.
//!
//! ## What it refuses
//!
//! - `No_Inspector_URL` when the endpoint has no debugger URL.

/// Resolves a target (`host:port`, `http://...`, or `ws://...`) to a ws URL.
pub async fn Fn(Target:&str) -> Result<String, String> {
	if Target.starts_with("ws://") {
		return Ok(Target.to_string());
	}

	let Base = if Target.starts_with("http://") {
		Target.to_string()
	} else {
		format!("http://{}", Target)
	};

	let Parsed = url::Url::parse(&Base).map_err(|_| "No_Inspector_URL".to_string())?;

	let Prefix = Parsed.path().trim_end_matches('/').to_string();

	let mut List = Parsed.clone();

	List.set_path(&format!("{}/json/list", Prefix));

	let Response = reqwest::get(List.as_str())
		.await
		.map_err(|Error| format!("connect:{}", Error))?;

	let Text = Response.text().await.map_err(|Error| Error.to_string())?;

	let Value = Tabular::JSON::Parse(&Text).map_err(|_| "No_Inspector_URL".to_string())?;

	let Items = Value.as_array().cloned().unwrap_or_default();

	for Item in Items.iter() {
		if let Some(URL) = Tabular::JSON::Str(Item, "webSocketDebuggerUrl") {
			return Ok(URL.to_string());
		}
	}

	Err("No_Inspector_URL".into())
}
