//! # WaterHarness::Harness::Launch: start the server under the inspector
//!
//! ## What this is
//!
//! Spawns `node --inspect=127.0.0.1:<Port> <Entry> --inspect-extensions` in
//! `ServerRoot` as a background child and returns a `Child::Guard`. The node
//! binary is `WATER_NODE` when set, otherwise `node` from `PATH`.
//!
//! `--inspect-extensions` is VS Code's server CLI flag, not a Node flag (Node
//! rejects it before the script and exits 9), so it is placed after the entry
//! where `server-main.js`'s argument parser sees it. `--inspect` stays before
//! the entry because it is the Node flag that opens the CDP endpoint Shock
//! resolves.
//!
//! ## What it refuses
//!
//! - A missing node binary: `Node_Missing`.
//! - Any other spawn failure: `Node_Spawn_Failed: <reason>`.

use std::{
	path::Path,
	process::{Command, Stdio},
};

/// The inspector bind address.
pub const Host:&str = "127.0.0.1";

/// The argument vector for one server launch.
pub fn Arguments(Port:u16, Entry:&str) -> Vec<String> {
	vec![
		format!("--inspect={}:{}", Host, Port),
		Entry.to_string(),
		"--inspect-extensions".to_string(),
	]
}

/// Spawns the server child in `ServerRoot`.
pub fn Fn(
	ServerRoot:&Path,

	Entry:&str,

	Port:u16,
) -> Result<super::Child::Guard, String> {
	let Program = std::env::var("WATER_NODE")
		.ok()
		.filter(|Value| !Value.trim().is_empty())
		.unwrap_or_else(|| "node".to_string());

	let Child = Command::new(&Program)
		.args(Arguments(Port, Entry))
		.current_dir(ServerRoot)
		.stdin(Stdio::null())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.spawn()
		.map_err(|Error| {
			match Error.kind() {
				std::io::ErrorKind::NotFound => {
					format!("Node_Missing: {}", Program)
				},

				_ => format!("Node_Spawn_Failed: {}", Error),
			}
		})?;

	Ok(super::Child::Guard::New(Child))
}
