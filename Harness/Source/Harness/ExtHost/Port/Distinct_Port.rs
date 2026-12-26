//! # Harness::Harness::ExtHost::Port::Distinct_Port: free port avoiding a set
//!
//! ## Contract
//!
//! - `Fn(Avoid:&[u16]) -> Result<u16, String>`: retries up to sixteen draws
//!   until a port not in `Avoid` is found; refuses as `Port_Unavailable`.
//!
//! ## Limits
//!
//! - A returned port is free at the moment of the call, not reserved.

/// Returns a free port not present in `Avoid`.
///
/// # Errors
///
/// Returns `Port_Unavailable` when `Free_Port` fails or sixteen draws all
/// collide with `Avoid`.
pub fn Fn(Avoid:&[u16]) -> Result<u16, String> {

	for _ in 0..16 {
		let Port = super::Free_Port()?;

		if !Avoid.contains(&Port) {
			return Ok(Port);
		}
	}

	Err("Port_Unavailable".into())
}
