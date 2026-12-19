//! # Shock::Resolve: target to webSocketDebuggerUrl
//!
//! ## What this is
//!
//! A `ws://` target passes through; otherwise `GET /json/list` over HTTP and
//! parse `webSocketDebuggerUrl` out of the JSON.
//!
//! ## What it refuses
//!
//! - `No_Inspector_Url` when the endpoint has no debugger URL.

use std::{
	io::{Read, Write},
	net::TcpStream,
	time::Duration,
};

/// Resolves a target (`host:port`, `http://...`, or `ws://...`) to a ws URL.
pub fn Fn(Target:&str) -> Result<String, String> {
	if Target.starts_with("ws://") {
		return Ok(Target.to_string());
	}

	let Base = if Target.starts_with("http://") {
		Target.to_string()
	} else {
		format!("http://{}", Target)
	};

	let Rest = Base.trim_start_matches("http://");

	let (HostPort, Prefix) = match Rest.find('/') {
		Some(Index) => (&Rest[..Index], &Rest[Index..]),

		None => (Rest, ""),
	};

	let mut Stream = TcpStream::connect(HostPort)
		.map_err(|Error| format!("connect:{}", Error))?;

	let _ = Stream.set_read_timeout(Some(Duration::from_secs(10)));

	let Suffix = format!("{}/json/list", Prefix.trim_end_matches('/'));

	let Request = format!(
		"GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
		Suffix, HostPort
	);

	Stream.write_all(Request.as_bytes()).map_err(|Error| Error.to_string())?;

	let mut Text = String::new();

	let _ = Stream.read_to_string(&mut Text);

	let Needle = "\"webSocketDebuggerUrl\"";

	let Some(Index) = Text.find(Needle) else {
		return Err("No_Inspector_Url".into());
	};

	let Rest = &Text[Index + Needle.len()..];

	let Some(Start) = Rest.find("ws://") else {
		return Err("No_Inspector_Url".into());
	};

	let Rest = &Rest[Start..];

	let Some(End) = Rest.find('"') else {
		return Err("No_Inspector_Url".into());
	};

	Ok(Rest[..End].to_string())
}
