//! # Harness::Harness::ExtHost::Session::Start: Start
//!
//! ## Contract
//!
//! - Leaf `Start` of `Harness::Harness::ExtHost::Session`; the parent router contract applies.

/// Waits for `ServerPort`, performs the handshake, returns the live session.
///
/// # Errors
///
/// Returns `Server_Exited: <status>` or `Server_Listen_Timeout` while waiting
/// for the port, `ExtHost_Connect_Failed` for a failed upgrade,
/// `ExtHost_Handshake_Failed` for a failed auth or control read, and
/// `ExtHost_Start_Failed: <reason>` when the connection type is refused.
pub async fn Fn(
	ServerPort:u16,

	ExtPort:u16,

	Process:&mut Child::Guard::Struct,

	InitData:Value,
) -> Result<Session, String> {
	let Stream = Connect::Fn(ServerPort, Process).await?;

	let mut Stream = Upgrade::Fn(Stream, ServerPort).await?;

	Send_Control::Fn(
		&mut Stream,
		&json!({
			"auth":"00000000000000000000",
			"data":Nonce::Fn(),
			"type":"auth"
		}),
	)
	.await?;

	let Signed = loop {
		let Value = Read_Control::Fn(&mut Stream).await?;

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

	Send_Control::Fn(
		&mut Stream,
		&json!({
			"args":{
				"language":"en",
				"port":ExtPort
			},
			"desiredConnectionType":ExtensionHost::Const,
			"signedData":Signed,
			"type":"connectionType"
		}),
	)
	.await?;

	let DebugPort = loop {
		let Value = Read_Control::Fn(&mut Stream).await?;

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
		Task:tokio::spawn(Session_Loop::Fn(Stream, InitData, Receiver, InitWatch)),
	})
}

use serde_json::{Value, json};
use tokio::sync::{mpsc, watch};

use crate::Harness::Child;
use crate::Harness::ExtHost::Handshake::Contract::ExtensionHost;
use crate::Harness::ExtHost::Handshake::{
	Connect,
	Read_Control,
	Send_Control,
	Upgrade,
};
use crate::Harness::ExtHost::Session::Contract::Session::Struct as Session;

use super::{Nonce, Session_Loop};
