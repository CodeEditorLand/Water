//! # Harness::Harness::ExtHost::Port: free localhost TCP ports
//!
//! ## Contract
//!
//! - `Free_Port` binds `127.0.0.1:0` and returns the assigned port.
//! - `Distinct_Port` retries up to sixteen draws until a port not in `Avoid` is
//!   found.
//! - Refuses an unbindable or unreadable port as `Port_Unavailable`.
//!
//! ## Limits
//!
//! - A returned port is free at the moment of the call, not reserved.
//! - No range, interface or protocol selection.

use std::net::TcpListener;

/// Returns a currently free localhost TCP port.
///
/// # Errors
///
/// Returns `Port_Unavailable` when no local port can be bound or read.
pub fn Free_Port() -> Result<u16, String> {
	let Listener = TcpListener::bind("127.0.0.1:0")
		.map_err(|_| "Port_Unavailable".to_string())?;

	Listener
		.local_addr()
		.map(|Address| Address.port())
		.map_err(|_| "Port_Unavailable".to_string())
}

/// Returns a free port not present in `Avoid`.
///
/// # Errors
///
/// Returns `Port_Unavailable` when `Free_Port` fails or sixteen draws all
/// collide with `Avoid`.
pub fn Distinct_Port(Avoid:&[u16]) -> Result<u16, String> {
	for _ in 0..16 {
		let Port = Free_Port()?;

		if !Avoid.contains(&Port) {
			return Ok(Port);
		}
	}

	Err("Port_Unavailable".into())
}
