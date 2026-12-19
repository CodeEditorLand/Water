//! # Shock::SendFrame: one masked WebSocket frame
//!
//! ## What this is
//!
//! Client-to-server frame: FIN + opcode in `First`, masked payload, length
//! 7-bit / 16-bit / 64-bit.
//!
//! ## What it refuses
//!
//! - A socket write failure.

use std::io::Write;
use std::net::TcpStream;

/// Writes one masked frame.
pub fn Fn(
	Stream:&mut TcpStream,
	First:u8,
	Payload:&[u8],
) -> Result<(), String> {
	let Mask = [0x12u8, 0x34, 0x56, 0x78];
	let mut Frame:Vec<u8> = Vec::new();
	Frame.push(First);

	if Payload.len() < 126 {
		Frame.push(0x80 | Payload.len() as u8);
	} else if Payload.len() <= 65535 {
		Frame.push(0x80 | 126);
		Frame.extend_from_slice(&(Payload.len() as u16).to_be_bytes());
	} else {
		Frame.push(0x80 | 127);
		Frame.extend_from_slice(&(Payload.len() as u64).to_be_bytes());
	}

	Frame.extend_from_slice(&Mask);

	for (Index, Byte) in Payload.iter().enumerate() {
		Frame.push(Byte ^ Mask[Index % 4]);
	}

	Stream.write_all(&Frame).map_err(|Error| Error.to_string())
}
