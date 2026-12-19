//! # Shock::SendText: a text frame
//!
//! ## What this is
//!
//! `SendFrame` with opcode `0x81`.
//!
//! ## What it refuses
//!
//! - A socket write failure.

use std::net::TcpStream;

/// Writes one text frame.
pub fn Fn(Stream:&mut TcpStream, Text:&str) -> Result<(), String> {
	crate::Shock::SendFrame::Fn(Stream, 0x81, Text.as_bytes())
}
