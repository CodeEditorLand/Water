//! # Shock::Protocol::Parse: ws URL to host, port, path
//!
//! ## Contract
//!
//! - `Fn(<URL>) -> Result<(String, u16, String), String>`: parses a `ws://` URL
//!   with the `url` crate into `(host, port, path)`, appending `?<query>` to
//!   the path when a query is present; the `ws` default port is 80.
//! - Refuses an unparsable URL, a scheme other than `ws` or a missing host
//!   (`Bad_URL`) and a missing port with no known default (`Bad_Port`)
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only the `ws` scheme is accepted; `wss` is refused as `Bad_URL`.
//! - The query string is concatenated verbatim; a URL fragment is dropped.

/// Parses a `ws://` URL into host, port and path (plus query).
///
/// # Errors
///
/// Returns `Bad_URL` when the URL does not parse, its scheme is not `ws` or it
/// has no host; returns `Bad_Port` when no port and no known default exist.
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

/// Checks URL splitting, the default `ws` port and refusal of bad URLs.
#[cfg(test)]
mod Tests {
	/// Asserts host, port, path and query split exactly.
	#[test]
	fn Parses_Host_Port_Path_And_Query() {
		let (Host, Port, Path) =
			crate::Shock::Parse::Fn("ws://127.0.0.1:9229/devtools/page/1?x=1")
				.unwrap();

		assert_eq!(Host, "127.0.0.1");

		assert_eq!(Port, 9229);

		assert_eq!(Path, "/devtools/page/1?x=1");
	}

	/// Asserts a `ws://` URL without a port resolves to port 80.
	#[test]
	fn Defaults_Ws_Port_To_Eighty() {
		let (Host, Port, Path) =
			crate::Shock::Parse::Fn("ws://example.test/").unwrap();

		assert_eq!(Host, "example.test");

		assert_eq!(Port, 80);

		assert_eq!(Path, "/");
	}

	/// Asserts a non-`ws` scheme and an unparsable URL both return `Bad_URL`.
	#[test]
	fn Refuses_Non_Ws_And_Bad_URLs() {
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
