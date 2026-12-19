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

#[cfg(test)]
mod Tests {
	#[test]
	fn Parses_Host_Port_Path_And_Query() {
		let (Host, Port, Path) =
			crate::Shock::Parse::Fn("ws://127.0.0.1:9229/devtools/page/1?x=1")
				.unwrap();

		assert_eq!(Host, "127.0.0.1");

		assert_eq!(Port, 9229);

		assert_eq!(Path, "/devtools/page/1?x=1");
	}

	#[test]
	fn Defaults_Ws_Port_To_Eighty() {
		let (Host, Port, Path) =
			crate::Shock::Parse::Fn("ws://example.test/").unwrap();

		assert_eq!(Host, "example.test");

		assert_eq!(Port, 80);

		assert_eq!(Path, "/");
	}

	#[test]
	fn Refuses_Non_Ws_And_Bad_Urls() {
		assert_eq!(
			crate::Shock::Parse::Fn("http://127.0.0.1:9229/").unwrap_err(),
			"Bad_URL"
		);

		assert_eq!(
			crate::Shock::Parse::Fn("not a url").unwrap_err(),
			"Bad_URL"
		);
	}
}
