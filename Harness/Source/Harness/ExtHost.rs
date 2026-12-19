//! # WaterHarness::Harness::ExtHost: start the server's extension host under inspect
//!
//! ## What this is
//!
//! The VS Code server does not spawn an extension host until a client opens an
//! `ExtensionHost` connection with `startParams.port`; `--inspect-extensions`
//! is not a server option. This stage opens that connection itself: it waits
//! for the server port, performs the raw WebSocket upgrade with
//! `skipWebSocketFrames=true`, sends the `auth` / `sign` / `connectionType`
//! control messages (`desiredConnectionType: 2`, `args: { language, port }`),
//! reads back `{ debugPort }`, and keeps the socket alive for the run.
//!
//! The server's `ExtensionHostConnection.start` then forks
//! `bootstrap-fork.js` with `--inspect=<debugPort>`, so Shock can resolve and
//! attach to the extension-host inspector target as well as the main target.
//!
//! ## What it refuses
//!
//! - A server that never listens or exits first: `Server_Exited: <status>` /
//!   `Server_Listen_Timeout`.
//! - A failed upgrade, handshake, or missing debug port:
//!   `ExtHost_Connect_Failed` / `ExtHost_Handshake_Failed` /
//!   `ExtHost_Start_Failed`.
//! - A leaked port or socket: `Port_Unavailable`; `Session::drop` aborts the
//!   reader task and closes the socket.

use std::{
	net::TcpListener,
	path::Path,
	time::{Duration, Instant},
};

use serde_json::{Value, json};
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
};

use super::Child;

/// VS Code IPC `ProtocolMessageType::Control`.
const Control:u8 = 2;

/// VS Code IPC protocol header length.
const HeaderLength:usize = 13;

/// `ConnectionType::ExtensionHost`.
const ExtensionHost:u64 = 2;

/// How long to wait for the server HTTP port.
const ListenTimeout:Duration = Duration::from_secs(30);

/// Delay between server-port polls.
const Poll:Duration = Duration::from_millis(250);

/// Per-step handshake timeout.
const StepTimeout:Duration = Duration::from_secs(10);

/// Fixed WebSocket nonce (the server only hashes it; it is not validated).
const Key:&str = "dGhlIHNhbXBsZSBub25jZQ==";

/// The live extension-host connection; keeps the socket open until dropped.
pub struct Session {
	/// The actual extension-host inspector port reported by the server.
	pub DebugPort:u16,

	Task:tokio::task::JoinHandle<()>,
}

impl Drop for Session {
	fn drop(&mut self) { self.Task.abort(); }
}

/// Returns a currently free localhost TCP port.
pub fn Free_Port() -> Result<u16, String> {
	let Listener = TcpListener::bind("127.0.0.1:0")
		.map_err(|_| "Port_Unavailable".to_string())?;

	Listener
		.local_addr()
		.map(|Address| Address.port())
		.map_err(|_| "Port_Unavailable".to_string())
}

/// Returns a free port not present in `Avoid`.
pub fn Distinct_Port(Avoid:&[u16]) -> Result<u16, String> {
	for _ in 0..16 {
		let Port = Free_Port()?;

		if !Avoid.contains(&Port) {
			return Ok(Port);
		}
	}

	Err("Port_Unavailable".into())
}

/// Neutralises a placeholder `node_modules/vsda` module that has no
/// `validator`/`signer` exports.
///
/// The server loads `vsda` when the directory exists and constructs
/// `new vsda.validator()` on every WebSocket upgrade; a stub directory crashes
/// every connection with `TypeError: this._vsdaMod.validator is not a
/// constructor`. A real module (one whose `index.js` mentions both exports) is
/// left alone; a stub is renamed to `vsda.disabled` so the server takes its
/// no-vsda path.
pub fn Disable_Stub_Vsda(ServerRoot:&Path) -> Result<(), String> {
	let Modules = ServerRoot.join("node_modules");

	let Vsda = Modules.join("vsda");

	let Index = Vsda.join("index.js");

	if !Index.is_file() {
		return Ok(());
	}

	let Text = std::fs::read_to_string(&Index).unwrap_or_default();

	if Text.contains("validator") && Text.contains("signer") {
		return Ok(());
	}

	let Disabled = Modules.join("vsda.disabled");

	if Disabled.exists() {
		std::fs::remove_dir_all(&Disabled)
			.map_err(|Error| format!("ExtHost_Prepare_Failed: {}", Error))?;
	}

	std::fs::rename(&Vsda, &Disabled)
		.map_err(|Error| format!("ExtHost_Prepare_Failed: {}", Error))?;

	eprintln!("disabled stub vsda module at {}", Vsda.display());

	Ok(())
}

/// Encodes one VS Code IPC protocol frame.
pub fn Frame(Type:u8, Body:&[u8]) -> Vec<u8> {
	let mut Out = Vec::with_capacity(HeaderLength + Body.len());

	Out.push(Type);

	Out.extend_from_slice(&0u32.to_be_bytes());

	Out.extend_from_slice(&0u32.to_be_bytes());

	Out.extend_from_slice(&(Body.len() as u32).to_be_bytes());

	Out.extend_from_slice(Body);

	Out
}

/// Encodes one `Control` frame carrying JSON text.
pub fn Control_Frame(Body:&str) -> Vec<u8> { Frame(Control, Body.as_bytes()) }

fn Nonce() -> String {
	format!(
		"{:x}-{:x}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.unwrap_or_default()
			.as_nanos()
	)
}

/// Waits for `ServerPort`, performs the handshake, returns the live session.
pub async fn Start(
	ServerPort:u16,

	ExtPort:u16,

	Process:&mut Child::Guard,
) -> Result<Session, String> {
	let Stream = Connect(ServerPort, Process).await?;

	let mut Stream = Upgrade(Stream, ServerPort).await?;

	Send_Control(
		&mut Stream,
		&json!({
			"type":"auth",
			"auth":"00000000000000000000",
			"data":Nonce()
		}),
	)
	.await?;

	let Signed = loop {
		let Value = Read_Control(&mut Stream).await?;

		if Value["type"] == "sign" {
			break Value["data"].as_str().unwrap_or_default().to_string();
		}

		if Value["type"] == "error" {
			return Err(format!(
				"ExtHost_Handshake_Failed: {}",
				Value["reason"].as_str().unwrap_or("auth")
			));
		}
	};

	Send_Control(
		&mut Stream,
		&json!({
			"type":"connectionType",
			"signedData":Signed,
			"desiredConnectionType":ExtensionHost,
			"args":{
				"language":"en",
				"port":ExtPort
			}
		}),
	)
	.await?;

	let DebugPort = loop {
		let Value = Read_Control(&mut Stream).await?;

		if let Some(Port) = Value.get("debugPort").and_then(Value::as_u64) {
			if Port > 0 && Port <= u16::MAX as u64 {
				break Port as u16;
			}
		}

		if Value["type"] == "error" {
			return Err(format!(
				"ExtHost_Start_Failed: {}",
				Value["reason"].as_str().unwrap_or("connection refused")
			));
		}
	};

	let Task = tokio::spawn(async move {
		let mut Buffer = [0u8; 4096];

		loop {
			match Stream.read(&mut Buffer).await {
				Ok(0) | Err(_) => break,

				Ok(_) => {},
			}
		}
	});

	Ok(Session { DebugPort, Task })
}

/// Waits until the server accepts TCP connections on `ServerPort`.
async fn Connect(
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
async fn Upgrade(
	mut Stream:TcpStream,

	ServerPort:u16,
) -> Result<TcpStream, String> {
	let Request = format!(
		"GET /?skipWebSocketFrames=true HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\
		 Upgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {}\r\n\
		 Sec-WebSocket-Version: 13\r\n\r\n",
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
			return Err("ExtHost_Connect_Failed: upgrade response too large".into());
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

async fn Send_Control(Stream:&mut TcpStream, Value:&Value) -> Result<(), String> {
	let Frame = Control_Frame(&Value.to_string());

	tokio::time::timeout(StepTimeout, Stream.write_all(&Frame))
		.await
		.map_err(|_| "ExtHost_Handshake_Failed: write timeout".to_string())?
		.map_err(|Error| format!("ExtHost_Handshake_Failed: {}", Error))
}

/// Reads frames until the next JSON `Control` message.
async fn Read_Control(Stream:&mut TcpStream) -> Result<Value, String> {
	loop {
		let mut Header = [0u8; HeaderLength];

		tokio::time::timeout(StepTimeout, Stream.read_exact(&mut Header))
			.await
			.map_err(|_| "ExtHost_Handshake_Failed: read timeout".to_string())?
			.map_err(|Error| {
				format!("ExtHost_Handshake_Failed: {}", Error)
			})?;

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

		let Value = serde_json::from_slice::<Value>(&Body)
			.map_err(|_| "ExtHost_Handshake_Failed: bad control JSON".to_string())?;

		return Ok(Value);
	}
}
