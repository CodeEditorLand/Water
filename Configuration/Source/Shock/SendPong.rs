//! # Shock::SendPong: a pong frame
//!
//! ## What this is
//!
//! `SendFrame` with opcode `0x8A` and the ping payload.
//!
//! ## What it refuses
//!
//! - A socket write failure.

use std::net::TcpStream;

/// Writes one pong frame.
pub fn Fn(Stream:&mut TcpStream, Payload:&[u8]) -> Result<(), String> {
	crate::Shock::SendFrame::Fn(Stream, 0x8A, Payload)
}
