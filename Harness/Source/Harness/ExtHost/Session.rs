//! # Harness::Harness::ExtHost::Session: the live extension-host connection
//!
//! ## Contract
//!
//! - `Start` runs the connect/upgrade/auth/connectionType handshake and returns
//!   a `Session` whose background loop owns the socket.
//! - `Session::Activate` waits for `Initialized` (30 s) and sends
//!   `$initializeWorkspace`.
//! - The loop acknowledges every incoming frame, answers `MainThread*` RPC
//!   requests with defaults, sends init data on `Ready` and configuration on
//!   `Initialized`.
//!
//! ## Limits
//!
//! - Keeps the connection alive only for the session's lifetime; dropping the
//!   `Session` aborts the task.
//! - Sends no further RPC beyond `$initializeWorkspace`; probe traffic goes
//!   through the inspector connection.

use std::time::Duration;

use serde_json::{Value, json};

use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
	sync::{mpsc, watch},
};

use super::{
	super::Child,
	Frame::Take_Frames,
	Handshake::{Connect, ExtensionHost, Read_Control, Send_Control, Upgrade},
};

/// A request the harness sends over the extension-host connection.
enum Command {

	/// An `RPCProtocol` request to `Proxy` calling `Method` with JSON `Args`.
	Request { Proxy:u8, Method:String, Args:Value },
}

/// The live extension-host connection; keeps the socket open until dropped.
pub struct Session {

	/// The actual extension-host inspector port reported by the server.
	pub DebugPort:u16,

	Commands:mpsc::UnboundedSender<Command>,

	Initialized:watch::Receiver<bool>,

	Task:tokio::task::JoinHandle<()>,
}

impl Session {

	/// Waits for the extension host to finish `Initialized`, then sends
	/// `$initializeWorkspace` to start extension activation.
	///
	/// # Errors
	///
	/// Returns `ExtHost_Init_Failed` when the reader task ends before
	/// `Initialized`, `ExtHost_Init_Timeout` after 30 seconds, and
	/// `ExtHost_Activate_Failed` when the command channel is closed.
	pub async fn Activate(&self) -> Result<(), String> {
		let mut Watch = self.Initialized.clone();

		let Deadline = tokio::time::Instant::now() + Duration::from_secs(30);

		loop {
			if *Watch.borrow() {
				break;
			}

			match tokio::time::timeout_at(Deadline, Watch.changed()).await {
				Ok(Ok(())) => {},

				Ok(Err(_)) => return Err("ExtHost_Init_Failed".into()),

				Err(_) => return Err("ExtHost_Init_Timeout".into()),
			}
		}

		self.Commands
			.send(Command::Request {
				Proxy:super::super::Activate::ExtHostWorkspace,

				Method:"$initializeWorkspace".to_string(),

				Args:super::super::Activate::Workspace_Args(),
			})
			.map_err(|_| "ExtHost_Activate_Failed".to_string())
	}
}

impl Drop for Session {

	fn drop(&mut self) { self.Task.abort(); }
}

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
///
/// # Errors
///
/// Returns `Server_Exited: <status>` or `Server_Listen_Timeout` while waiting
/// for the port, `ExtHost_Connect_Failed` for a failed upgrade,
/// `ExtHost_Handshake_Failed` for a failed auth or control read, and
/// `ExtHost_Start_Failed: <reason>` when the connection type is refused.
pub async fn Start(
	ServerPort:u16,

	ExtPort:u16,

	Process:&mut Child::Guard,

	InitData:Value,
) -> Result<Session, String> {

	let Stream = Connect(ServerPort, Process).await?;

	let mut Stream = Upgrade(Stream, ServerPort).await?;

	Send_Control(
		&mut Stream,

		&json!({
			"auth":"00000000000000000000",
			"data":Nonce(),
			"type":"auth"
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
			"args":{
				"language":"en",
				"port":ExtPort
			},
			"desiredConnectionType":ExtensionHost,
			"signedData":Signed,
			"type":"connectionType"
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

	let (Commands, Receiver) = mpsc::unbounded_channel();

	let (InitWatch, InitReceiver) = watch::channel(false);

	Ok(Session {
		Commands,
		DebugPort,
		Initialized:InitReceiver,
		Task:tokio::spawn(Session_Loop(Stream, InitData, Receiver, InitWatch)),
	})
}

/// The extension-host connection loop: reads `PersistentProtocol` frames,
/// acknowledges them, answers `MainThread*` RPC requests and sends the
/// handshake requests.
async fn Session_Loop(
	mut Stream:TcpStream,

	InitData:Value,

	mut Commands:mpsc::UnboundedReceiver<Command>,

	InitWatch:watch::Sender<bool>,
) {

	let InitBytes =
		serde_json::to_vec(&InitData).unwrap_or_else(|_| b"{}".to_vec());

	let mut Buffer:Vec<u8> = Vec::new();

	let mut Chunk = [0u8; 4096];

	let mut NextFrame:u32 = 1;

	let mut NextReq:u32 = 1;

	let mut LastIncoming:u32 = 0;

	let mut InitSent = false;

	let mut ConfigSent = false;

	loop {
		tokio::select! {
			Read = Stream.read(&mut Chunk) => {
				match Read {
					Ok(0) | Err(_) => break,

					Ok(Count) => {
						Buffer.extend_from_slice(&Chunk[..Count]);

						let Frames = match Take_Frames(&mut Buffer) {
							Ok(Frames) => Frames,

							Err(()) => break,
						};

						for (Type, ID, Body) in Frames {
							if Type != super::super::Activate::Regular {
								continue;
							}

							if ID > LastIncoming {
								LastIncoming = ID;
							}

							let AckFrame = super::super::Activate::Frame(
								super::super::Activate::Ack,

								0,

								LastIncoming,

								&[],
							);

							if Stream.write_all(&AckFrame).await.is_err() {
								return;
							}

							if Body.len() == 1 && Body[0] == 2 && !InitSent {
								InitSent = true;

								let Out = super::super::Activate::Frame(
									super::super::Activate::Regular,

									NextFrame,

									LastIncoming,

									&InitBytes,
								);

								NextFrame += 1;

								if Stream.write_all(&Out).await.is_err() {
									return;
								}

								continue;
							}

							if Body.len() == 1 && Body[0] == 1 && !ConfigSent {
								ConfigSent = true;

								let Request = super::super::Activate::Rpc_Request(
									NextReq,

									super::super::Activate::ExtHostConfiguration,

									"$initializeConfiguration",

									&json!([super::super::Activate::Config_Data()]),
								);

								NextReq += 1;

								let Out = super::super::Activate::Frame(
									super::super::Activate::Regular,

									NextFrame,

									LastIncoming,

									&Request,
								);

								NextFrame += 1;

								if Stream.write_all(&Out).await.is_err() {
									return;
								}

								let _ = InitWatch.send(true);

								continue;
							}

							if let Some((Req, _Proxy, Method)) =
								super::super::Activate::Parse_Request(&Body)

							{
								let Reply = super::super::Activate::Reply_For(&Method);

								let BodyOut =
									super::super::Activate::Rpc_Reply_JSON(Req, &Reply);

								let Out = super::super::Activate::Frame(
									super::super::Activate::Regular,

									NextFrame,

									LastIncoming,

									&BodyOut,
								);

								NextFrame += 1;

								if Stream.write_all(&Out).await.is_err() {
									return;
								}
							}
						}
					},
				}
			},

			Command = Commands.recv() => {
				let Some(Command::Request { Proxy, Method, Args }) = Command
				else {
					break;
				};

				let Request =
					super::super::Activate::Rpc_Request(NextReq, Proxy, &Method, &Args);

				NextReq += 1;

				let Out = super::super::Activate::Frame(
					super::super::Activate::Regular,

					NextFrame,

					LastIncoming,

					&Request,
				);

				NextFrame += 1;

				if Stream.write_all(&Out).await.is_err() {
					break;
				}
			},
		}
	}
}
