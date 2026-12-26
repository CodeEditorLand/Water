//! # Harness::Harness::Stage::Launch::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Harness::Harness::Stage::Launch`; the parent router contract
//!   applies.

/// Spawns the server child in `ServerRoot`.
///
/// # Errors
///
/// Returns `Node_Missing: <program>` when the node binary is not found and
/// `Node_Spawn_Failed: <message>` for any other spawn failure.
pub fn Fn(
	ServerRoot:&Path,

	Settings:&Settings,
) -> Result<crate::Harness::Child::Guard::Struct, String> {

	let Program = std::env::var("WATER_NODE")
		.ok()
		.filter(|Value| !Value.trim().is_empty())
		.unwrap_or_else(|| "node".to_string());

	let mut Process = Command::new(&Program);

	for (Name, Value) in &Settings.Environment {
		Process.env(Name, Value);
	}

	for Name in &Settings.Remove {
		Process.env_remove(Name);
	}

	let LogPath = Settings.LogDir.join("Server.log");

	std::fs::create_dir_all(&Settings.LogDir)
		.map_err(|Error| format!("Node_Spawn_Failed: {}", Error))?;

	let Stdout = std::fs::File::create(&LogPath)
		.map_err(|Error| format!("Node_Spawn_Failed: {}", Error))?;

	let Stderr = Stdout
		.try_clone()
		.map_err(|Error| format!("Node_Spawn_Failed: {}", Error))?;

	Process
		.args(Settings.Arguments())
		.current_dir(ServerRoot)
		.stdin(Stdio::null())
		.stdout(Stdio::from(Stdout))
		.stderr(Stdio::from(Stderr));

	#[cfg(unix)]
	{
		Process.process_group(0);

		use std::os::unix::process::CommandExt;
	}

	Ok(crate::Harness::Child::Guard::Struct::New(Process.spawn().map_err(
		|Error| {
			match Error.kind() {
				std::io::ErrorKind::NotFound => {
					format!("Node_Missing: {}", Program)
				},

				_ => format!("Node_Spawn_Failed: {}", Error),
			}
		},
	)?))
}

use std::{
	path::Path,
	process::{Command, Stdio},
};

use super::Settings::Struct as Settings;
