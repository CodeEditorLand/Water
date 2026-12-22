//! # Harness::Harness::ExtHost::Frame: VS Code IPC protocol frames
//!
//! ## Contract
//!
//! - `Frame` encodes the 13-byte `PersistentProtocol` header (type, id, ack,
//!   length) followed by the body; `Control_Frame` uses type `2`.
//! - `Take_Frames` drains every complete frame from `Buffer` and refuses a
//!   frame over 16 MiB.
//! - Incomplete headers or bodies stay in the buffer for the next read.
//!
//! ## Limits
//!
//! - Encodes and splits frames only; it does not interpret message payloads.
//! - No length prefix beyond the protocol's own 32-bit field.

/// VS Code IPC `ProtocolMessageType::Control`.
pub(super) const Control:u8 = 2;

/// VS Code IPC protocol header length.
pub(super) const HeaderLength:usize = 13;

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

/// Extracts every complete `PersistentProtocol` frame from `Buffer`.
pub(super) fn Take_Frames(
	Buffer:&mut Vec<u8>,
) -> Result<Vec<(u8, u32, Vec<u8>)>, ()> {

	let mut Out = Vec::new();

	loop {
		if Buffer.len() < HeaderLength {
			break;
		}

		let Type = Buffer[0];

		let ID =
			u32::from_be_bytes([Buffer[1], Buffer[2], Buffer[3], Buffer[4]]);

		let Length =
			u32::from_be_bytes([Buffer[9], Buffer[10], Buffer[11], Buffer[12]])

				as usize;

		if Length > 16 * 1024 * 1024 {
			return Err(());
		}

		if Buffer.len() < HeaderLength + Length {
			break;
		}

		let Body = Buffer[HeaderLength..HeaderLength + Length].to_vec();

		Buffer.drain(..HeaderLength + Length);

		Out.push((Type, ID, Body));
	}

	Ok(Out)
}
