//! # Shock::Connect: target to an open WebSocket stream
//!
//! ## What this is
//!
//! `Resolve` → `Parse` → TCP connect → timeouts → `Handshake`.
//!
//! ## What it refuses
//!
//! - Connection, resolve, parse or handshake failures.

use std::net::TcpStream;
use std::time::Duration;

/// Connects to `Target` and completes the WebSocket handshake.
pub fn Fn(Target:&str) -> Result<TcpStream, String> {
	let Url = crate::Shock::Resolve::Fn(Target)?;
	let (Host, Port, Path) = crate::Shock::Parse::Fn(&Url)?;
	let mut Stream = TcpStream::connect((Host.as_str(), Port))
		.map_err(|Error| format!("connect:{}", Error))?;
	let _ = Stream.set_read_timeout(Some(Duration::from_secs(10)));
	let _ = Stream.set_write_timeout(Some(Duration::from_secs(10)));
	crate::Shock::Handshake::Fn(&mut Stream, &Host, Port, &Path)?;

	Ok(Stream)
}
