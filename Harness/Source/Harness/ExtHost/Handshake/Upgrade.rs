//! # Harness::Harness::ExtHost::Handshake::Upgrade: Upgrade
//!
//! ## Contract
//!
//! - Leaf `Upgrade` of `Harness::Harness::ExtHost::Handshake`; the parent
//!   router contract applies.

/// Sends the HTTP WebSocket upgrade and verifies the `101` response.
pub(in crate::Harness::ExtHost) async fn Fn(
	mut Stream:TcpStream,

	ServerPort:u16,
) -> Result<TcpStream, String> {

	tokio::time::timeout(
		StepTimeout::Const,

		Stream.write_all(
			format!(
				"GET /?skipWebSocketFrames=true HTTP/1.1\r\nHost: \
		 127.0.0.1:{}\r\nUpgrade: websocket\r\nConnection: \
		 Upgrade\r\nSec-WebSocket-Key: {}\r\nSec-WebSocket-Version: 13\r\n\r\n",
				ServerPort,

				Key::Const
			)
			.as_bytes(),
		),
	)
	.await
	.map_err(|_| "ExtHost_Connect_Failed: upgrade timeout".to_string())?
	.map_err(|Error| format!("ExtHost_Connect_Failed: {}", Error))?;

	let mut Buffer = Vec::new();

	let mut Chunk = [0u8; 1024];

	loop {
		let Read =
			tokio::time::timeout(StepTimeout::Const, Stream.read(&mut Chunk))
				.await
				.map_err(|_| {
					"ExtHost_Connect_Failed: upgrade timeout".to_string()
				})?
				.map_err(|Error| {
					format!("ExtHost_Connect_Failed: {}", Error)
				})?;

		if Read == 0 {
			return Err("ExtHost_Connect_Failed: closed during upgrade".into());
		}

		Buffer.extend_from_slice(&Chunk[..Read]);

		if Buffer.windows(4).any(|Window| Window == b"\r\n\r\n") {
			break;
		}

		if Buffer.len() > 8192 {
			return Err(
				"ExtHost_Connect_Failed: upgrade response too large".into()
			);
		}
	}

	let Head = String::from_utf8_lossy(&Buffer);

	if !Head.starts_with("HTTP/1.1 101") {
		return Err(format!(
			"ExtHost_Connect_Failed: upgrade rejected: {}",

			Head.lines().next().unwrap_or("")
		));
	}

	Ok(Stream)
}

use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
};

use super::Contract::{Key, StepTimeout};
