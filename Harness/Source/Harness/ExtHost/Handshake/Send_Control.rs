//! # Harness::Harness::ExtHost::Handshake::Send_Control: Send Control
//!
//! ## Contract
//!
//! - Leaf `Send_Control` of `Harness::Harness::ExtHost::Handshake`; the parent
//!   router contract applies.

/// Sends one JSON `Control` message over the socket.
pub(in crate::Harness::ExtHost) async fn Fn(
	Stream:&mut TcpStream,

	Value:&Value,
) -> Result<(), String> {

	tokio::time::timeout(
		StepTimeout::Const,

		Stream.write_all(&Control_Frame::Fn(&Value.to_string())),
	)
	.await
	.map_err(|_| "ExtHost_Handshake_Failed: write timeout".to_string())?
	.map_err(|Error| format!("ExtHost_Handshake_Failed: {}", Error))
}

use serde_json::Value;

use tokio::{io::AsyncWriteExt, net::TcpStream};

use crate::Harness::ExtHost::Frame::Codec::Control_Frame;

use super::Contract::StepTimeout;
