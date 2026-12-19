//! # Shock::Parse: ws URL to host, port, path
//!
//! ## What this is
//!
//! Splits `ws://host:port/path` into its parts with the `url` crate (port
//! defaults to 80 for `ws`).
//!
//! ## What it refuses
//!
//! - `Bad_URL` / `Bad_Port`.

/// Parses a `ws://` URL.
pub fn Fn(URL:&str) -> Result<(String, u16, String), String> {
	let Parsed = url::Url::parse(URL).map_err(|_| "Bad_URL")?;

	if Parsed.scheme() != "ws" {
		return Err("Bad_URL".into());
	}

	let Host = Parsed.host_str().ok_or("Bad_URL")?.to_string();

	let Port = Parsed.port_or_known_default().ok_or("Bad_Port")?;

	let mut Path = Parsed.path().to_string();

	if let Some(Query) = Parsed.query() {
		Path = format!("{}?{}", Path, Query);
	}

	Ok((Host, Port, Path))
}
