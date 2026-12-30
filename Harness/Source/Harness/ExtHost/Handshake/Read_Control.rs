//! # Harness::Harness::ExtHost::Handshake::Read_Control: Read Control
//!
//! ## Contract
//!
//! - Leaf `Read_Control` of `Harness::Harness::ExtHost::Handshake`; the parent
//!   router contract applies.

/// Reads frames until the next JSON `Control` message.
pub(in crate::Harness::ExtHost) async fn Fn(
	Stream:&mut TcpStream,
) -> Result<Value, String> {

	loop {
		let mut Header = [0u8; HeaderLength::Const];

		tokio::time::timeout(
			StepTimeout::Const,

			Stream.read_exact(&mut Header),
		)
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
			tokio::time::timeout(
				StepTimeout::Const,

				Stream.read_exact(&mut Body),
			)
			.await
			.map_err(|_| "ExtHost_Handshake_Failed: read timeout".to_string())?
			.map_err(|Error| format!("ExtHost_Handshake_Failed: {}", Error))?;
		}

		if Type != Control::Const {
			continue;
		}

		return Ok(serde_json::from_slice::<Value>(&Body).map_err(|_| {
			"ExtHost_Handshake_Failed: bad control JSON".to_string()
		})?);
	}
}

use serde_json::Value;

use tokio::{io::AsyncReadExt, net::TcpStream};

use crate::Harness::ExtHost::Frame::Contract::{Control, HeaderLength};

use super::Contract::StepTimeout;
