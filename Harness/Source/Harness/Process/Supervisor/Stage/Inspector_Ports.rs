//! # Harness::Harness::Process::Supervisor::Stage::Inspector_Ports: Inspector Ports
//!
//! ## Contract
//!
//! - Leaf `Inspector_Ports` of `Harness::Harness::Process::Supervisor::Stage`;
//!   the parent router contract applies.

/// Allocates the server port and the distinct extension-host inspector port.
pub(in crate::Harness::Process::Supervisor) fn Fn(
	Port:u16,
) -> Result<(u16, u16), String> {

	let ServerPort = ExtHost::Port::Free_Port()?;

	let ExtPort = ExtHost::Port::Distinct_Port::Fn(&[Port, ServerPort])?;

	Ok((ServerPort, ExtPort))
}

use crate::Harness::ExtHost;
