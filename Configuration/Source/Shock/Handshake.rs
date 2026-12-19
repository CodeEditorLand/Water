//! # Shock::Handshake: HTTP upgrade to WebSocket
//!
//! ## What this is
//!
//! Sends the RFC 6455 upgrade request and reads until the blank line; accepts
//! only `101`.
//!
//! ## What it refuses
//!
//! - `Handshake_Closed`, `Handshake_Too_Large`, `Handshake_Refused`.

use std::{
	io::{Read, Write},
	net::TcpStream,
};

/// Performs the WebSocket handshake on `Stream`.
pub fn Fn(
	Stream:&mut TcpStream,

	Host:&str,

	Port:u16,

	Path:&str,
) -> Result<(), String> {
	Stream
		.write_all(
			format!(
				"GET {} HTTP/1.1\r\nHost: {}:{}\r\nUpgrade: \
				 websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: \
				 dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n",
				Path, Host, Port
			)
			.as_bytes(),
		)
		.map_err(|Error| Error.to_string())?;

	let mut Seen:Vec<u8> = Vec::new();

	let mut Byte = [0u8; 1];

	while !Seen.ends_with(b"\r\n\r\n") {
		match Stream.read(&mut Byte) {
			Ok(0) => return Err("Handshake_Closed".into()),

			Ok(_) => Seen.push(Byte[0]),

			Err(Error) => return Err(format!("Handshake:{}", Error)),
		}

		if Seen.len() > 8192 {
			return Err("Handshake_Too_Large".into());
		}
	}

	let Text = String::from_utf8_lossy(&Seen);

	if !Text.starts_with("HTTP/1.1 101") && !Text.starts_with("HTTP/1.0 101") {
		return Err(format!(
			"Handshake_Refused:{}",
			Text.lines().next().unwrap_or("")
		));
	}

	Ok(())
}
