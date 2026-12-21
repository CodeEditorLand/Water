//! # Harness::Harness::ExtHost::Handshake: connect and authenticate to the server
//!
//! ## Contract
//!
//! - `Connect` waits up to 30 s for the server TCP port, polling every 250 ms
//!   and refusing a server that exits first (`Server_Exited`).
//! - `Upgrade` sends the `skipWebSocketFrames=true` HTTP upgrade and requires a
//!   `101` response before returning the stream.
//! - `Send_Control` / `Read_Control` exchange JSON control frames, skipping
//!   non-control frames and refusing a body over 8 MiB.
//!
//! ## Limits
//!
//! - Each step is bounded by a 10 s timeout; it does not retry a failed step.
//! - Reads frames only for the handshake; the live loop lives in `Session`.

use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
};

use super::{
	super::Child,
	Frame::{Control, Control_Frame, HeaderLength},
};

/// `ConnectionType::ExtensionHost`.
pub(super) const ExtensionHost:u64 = 2;

/// How long to wait for the server HTTP port.
const ListenTimeout:Duration = Duration::from_secs(30);

/// Delay between server-port polls.
const Poll:Duration = Duration::from_millis(250);

/// Per-step handshake timeout.
const StepTimeout:Duration = Duration::from_secs(10);

/// Fixed WebSocket nonce (the server only hashes it; it is not validated).
const Key:&str = "dGhlIHNhbXBsZSBub25jZQ==";

/// Waits until the server accepts TCP connections on `ServerPort`.
pub(super) async fn Connect(
	ServerPort:u16,

	Process:&mut Child::Guard,
) -> Result<TcpStream, String> {
	let Address = format!("127.0.0.1:{}", ServerPort);

	let Deadline = Instant::now() + ListenTimeout;

	loop {
		if let Some(Status) = Process.Try_Wait()? {
			return Err(format!("Server_Exited: {}", Status));
		}

		match tokio::time::timeout(Poll, TcpStream::connect(&Address)).await {
			Ok(Ok(Stream)) => return Ok(Stream),

			_ => {},
		}

		if Instant::now() >= Deadline {
			return Err("Server_Listen_Timeout".into());
		}

		tokio::time::sleep(Poll).await;
	}
}

/// Sends the HTTP WebSocket upgrade and verifies the `101` response.
pub(super) async fn Upgrade(
	mut Stream:TcpStream,

	ServerPort:u16,
) -> Result<TcpStream, String> {
	let Request = format!(
		"GET /?skipWebSocketFrames=true HTTP/1.1\r\nHost: \
		 127.0.0.1:{}\r\nUpgrade: websocket\r\nConnection: \
		 Upgrade\r\nSec-WebSocket-Key: {}\r\nSec-WebSocket-Version: 13\r\n\r\n",
		ServerPort, Key
	);

	tokio::time::timeout(StepTimeout, Stream.write_all(Request.as_bytes()))
		.await
		.map_err(|_| "ExtHost_Connect_Failed: upgrade timeout".to_string())?
		.map_err(|Error| format!("ExtHost_Connect_Failed: {}", Error))?;

	let mut Buffer = Vec::new();

	let mut Chunk = [0u8; 1024];

	loop {
		let Read = tokio::time::timeout(StepTimeout, Stream.read(&mut Chunk))
			.await
			.map_err(|_| "ExtHost_Connect_Failed: upgrade timeout".to_string())?
			.map_err(|Error| format!("ExtHost_Connect_Failed: {}", Error))?;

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

/// Sends one JSON `Control` message over the socket.
pub(super) async fn Send_Control(
	Stream:&mut TcpStream,

	Value:&Value,
) -> Result<(), String> {
	let Frame = Control_Frame(&Value.to_string());

	tokio::time::timeout(StepTimeout, Stream.write_all(&Frame))
		.await
		.map_err(|_| "ExtHost_Handshake_Failed: write timeout".to_string())?
		.map_err(|Error| format!("ExtHost_Handshake_Failed: {}", Error))
}

/// Reads frames until the next JSON `Control` message.
pub(super) async fn Read_Control(
	Stream:&mut TcpStream,
) -> Result<Value, String> {
	loop {
		let mut Header = [0u8; HeaderLength];

		tokio::time::timeout(StepTimeout, Stream.read_exact(&mut Header))
			.await
			.map_err(|_| "ExtHost_Handshake_Failed: read timeout".to_string())?
			.map_err(|Error| format!("ExtHost_Handshake_Failed: {}", Error))?;

		let Type = Header[0];

		let Length =
			u32::from_be_bytes([Header[9], Header[10], Header[11], Header[12]])
				as usize;

		if Length > 8 * 1024 * 1024 {
			return Err("ExtHost_Handshake_Failed: frame too large".into());
		}

		let mut Body = vec![0u8; Length];

		if Length > 0 {
			tokio::time::timeout(StepTimeout, Stream.read_exact(&mut Body))
				.await
				.map_err(|_| {
					"ExtHost_Handshake_Failed: read timeout".to_string()
				})?
				.map_err(|Error| {
					format!("ExtHost_Handshake_Failed: {}", Error)
				})?;
		}

		if Type != Control {
			continue;
		}

		let Value = serde_json::from_slice::<Value>(&Body).map_err(|_| {
			"ExtHost_Handshake_Failed: bad control JSON".to_string()
		})?;

		return Ok(Value);
	}
}
