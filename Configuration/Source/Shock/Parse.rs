//! # Shock::Parse: ws URL to host, port, path
//!
//! ## What this is
//!
//! Splits `ws://host:port/path` into its parts (port defaults to 80).
//!
//! ## What it refuses
//!
//! - `Bad_URL` / `Bad_Port`.

/// Parses a `ws://` URL.
pub fn Fn(URL:&str) -> Result<(String, u16, String), String> {
	let Rest = URL.strip_prefix("ws://").ok_or("Bad_URL")?;

	let (HostPort, Path) = match Rest.find('/') {
		Some(Index) => (&Rest[..Index], &Rest[Index..]),

		None => (Rest, "/"),
	};

	let (Host, Port) = match HostPort.rsplit_once(':') {
		Some((Host, Port)) => {
			(Host.to_string(), Port.parse::<u16>().map_err(|_| "Bad_Port")?)
		},

		None => (HostPort.to_string(), 80u16),
	};

	Ok((Host, Port, Path.to_string()))
}
