//! # Harness::Harness::ExtHost::Session::Session_Loop: Session Loop
//!
//! ## Contract
//!
//! - Leaf `Session_Loop` of `Harness::Harness::ExtHost::Session`; the parent router contract applies.

/// The extension-host connection loop: reads `PersistentProtocol` frames,
/// acknowledges them, answers `MainThread*` RPC requests and sends the
/// handshake requests.
pub(super) async fn Fn(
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

						let Frames = match Take_Frames::Fn(&mut Buffer) {
							Ok(Frames) => Frames,

							Err(()) => break,
						};

						for (Type, ID, Body) in Frames {
							if Type != Activate_Contract::Regular::Const {
								continue;
							}

							if ID > LastIncoming {
								LastIncoming = ID;
							}

							let AckFrame = Activate_Protocol::Frame::Fn(
								Activate_Contract::Ack::Const,

								0,

								LastIncoming,

								&[],
							);

							if Stream.write_all(&AckFrame).await.is_err() {
								return;
							}

							if Body.len() == 1 && Body[0] == 2 && !InitSent {
								InitSent = true;

								let Out = Activate_Protocol::Frame::Fn(
									Activate_Contract::Regular::Const,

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

								let Request = Activate_Protocol::Rpc_Request::Fn(
									NextReq,

									Activate_Contract::ExtHostConfiguration::Const,

									"$initializeConfiguration",

									&json!([Activate_Data::Config_Data::Fn()]),
								);

								NextReq += 1;

								let Out = Activate_Protocol::Frame::Fn(
									Activate_Contract::Regular::Const,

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
								Activate_Protocol::Parse_Request::Fn(&Body)

							{
								let Reply = Activate_Protocol::Reply_For::Fn(&Method);

								let BodyOut =
									Activate_Protocol::Rpc_Reply_JSON::Fn(Req, &Reply);

								let Out = Activate_Protocol::Frame::Fn(
									Activate_Contract::Regular::Const,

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
					Activate_Protocol::Rpc_Request::Fn(NextReq, Proxy, &Method, &Args);

				NextReq += 1;

				let Out = Activate_Protocol::Frame::Fn(
					Activate_Contract::Regular::Const,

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

use serde_json::{Value, json};
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
	sync::{mpsc, watch},
};

use crate::Harness::ExtHost::Frame::Codec::Take_Frames;
use crate::Harness::ExtHost::Session::Contract::Command::Enum as Command;
use crate::Harness::Stage::Activate::Contract as Activate_Contract;
use crate::Harness::Stage::Activate::Data as Activate_Data;
use crate::Harness::Stage::Activate::Protocol as Activate_Protocol;
