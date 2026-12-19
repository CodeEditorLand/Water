//! # Shock::ReadText: read frames until a text frame
//!
//! ## What this is
//!
//! Reads a WebSocket frame (7/16/64-bit length, optional mask), answers pings
//! with pongs, returns text frames, refuses close frames.
//!
//! ## What it refuses
//!
//! - `Closed` on a close frame, or a socket error.

use std::{io::Read, net::TcpStream};

/// Reads the next text frame payload.
pub fn Fn(Stream:&mut TcpStream) -> Result<String, String> {
	loop {
		let mut Head = [0u8; 2];

		Stream.read_exact(&mut Head).map_err(|Error| Error.to_string())?;

		let Opcode = Head[0] & 0x0F;

		let Masked = Head[1] & 0x80 != 0;

		let mut Length = (Head[1] & 0x7F) as usize;

		if Length == 126 {
			let mut Bytes = [0u8; 2];

			Stream.read_exact(&mut Bytes).map_err(|Error| Error.to_string())?;

			Length = u16::from_be_bytes(Bytes) as usize;
		} else if Length == 127 {
			let mut Bytes = [0u8; 8];

			Stream.read_exact(&mut Bytes).map_err(|Error| Error.to_string())?;

			Length = u64::from_be_bytes(Bytes) as usize;
		}

		let mut Mask = [0u8; 4];

		if Masked {
			Stream.read_exact(&mut Mask).map_err(|Error| Error.to_string())?;
		}

		let mut Payload = vec![0u8; Length];

		Stream.read_exact(&mut Payload).map_err(|Error| Error.to_string())?;

		if Masked {
			for (Index, Byte) in Payload.iter_mut().enumerate() {
				*Byte ^= Mask[Index % 4];
			}
		}

		match Opcode {
			0x1 => return Ok(String::from_utf8_lossy(&Payload).to_string()),

			0x8 => return Err("Closed".into()),

			0x9 => {
				crate::Shock::SendPong::Fn(Stream, &Payload)?;

				continue;
			},

			_ => continue,
		}
	}
}
