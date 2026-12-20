//! # Harness::Harness::Launch: start the server under the inspector
//!
//! ## Contract
//!
//! - `Fn(ServerRoot, Settings) -> Result<Child::Guard, String>`: spawns `node
//!   --inspect=127.0.0.1:<Port> <Entry>` plus the VS Code server flags in
//!   `ServerRoot` as a background child and returns a `Child::Guard`.
//! - `Settings::New(ServerRoot, WaterDir, Entry, Port, ServerPort) ->
//!   Settings`: builds the settings for one run.
//! - `Settings::Arguments(&self) -> Vec<String>`: the argument vector; `MUST`
//!   keep `--inspect` before the entry (a Node flag) and the VS Code server
//!   flags after it where `server-main.js` parses them.
//! - `MUST` use `WATER_NODE` when it is non-blank, otherwise `node` from
//!   `PATH`.
//! - `MUST NOT` pass `--extensionDevelopmentPath` or `--inspect-extensions`:
//!   neither is in the server's option table (`serverOptions`) and passing them
//!   only prints "Ignoring option ... not supported for server"; the extension
//!   host debug port is sent by `ExtHost` in the ExtensionHost connection
//!   `startParams`, which `ExtensionHostConnection.start` turns into
//!   `--inspect=<port>`.
//! - `MUST` spawn the child with `process_group(0)` on Unix so the server and
//!   the extension host it forks share a process group `Child::Guard::Stop` can
//!   kill as a tree.
//! - `MUST` redirect the server child's stdout and stderr to
//!   `<LogDir>/Server.log` (the forked extension host inherits them) so the run
//!   leaves logs under `WaterDir/Harness/`.
//! - Refuses a missing node binary (`Node_Missing: <program>`) and any other
//!   spawn failure (`Node_Spawn_Failed: <message>`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not wait for the server to listen or check that `Entry` exists;
//!   readiness is `Ready::Fn`'s contract.
//! - Captures stdout/stderr only; VS Code's own `remoteexthost.log` is copied
//!   by `Logs::Capture` after the run.
//!
//! Because: `--host 127.0.0.1` binds the server to IPv4 so the harness's raw
//! connection matches the inspector's loopback address, and `--extensions-dir`,
//! `--port`, `--without-connection-token`, `--user-data-dir` and
//! `--server-data-dir` give the harness a known extension root, endpoint and
//! state directory under `WaterDir`.

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

/// The inspector bind address.
pub const Host:&str = "127.0.0.1";

/// The server launch settings.
#[derive(Debug, Clone)]
pub struct Settings {

	/// Entry file relative to `ServerRoot` (`serve.js` or
	/// `out/server-main.js`).
	pub Entry:String,

	/// User extension root passed as `--extensions-dir`.
	pub ExtensionsDir:PathBuf,

	/// Extra environment variables for the server child and its descendants
	/// (`WATER_EVENTS_SOCK` points the probe addon at the live socket).
	pub Environment:Vec<(String, String)>,

	/// Directory where `Server.log` captures the child's stdout/stderr
	/// (`<WaterDir>/Harness`).
	pub LogDir:PathBuf,

	/// Main node inspector port (`--inspect=127.0.0.1:<Port>`).
	pub Port:u16,

	/// Environment variables removed from the child (`WATER_EVENTS_STORE`,
	/// because the harness owns the durable store and the addon must not open
	/// a second handle on the same journal).
	pub Remove:Vec<String>,

	/// Server data directory (`--server-data-dir`).
	pub ServerDataDir:PathBuf,

	/// VS Code server HTTP/WebSocket port (`--port`).
	pub ServerPort:u16,

	/// Server user data directory (`--user-data-dir`).
	pub UserDataDir:PathBuf,
}

impl Settings {

	/// Builds the server launch settings for one harness run.
	pub fn New(
		ServerRoot:&Path,

		WaterDir:&Path,

		Entry:&str,

		Port:u16,

		ServerPort:u16,
	) -> Self {
		let Harness = WaterDir.join("Harness").join("Server");

		let Socket = super::Live::Socket(WaterDir);

		Self {
			Entry:Entry.to_string(),

			ExtensionsDir:ServerRoot.join("extensions"),

			Environment:vec![(
				"WATER_EVENTS_SOCK".to_string(),

				Socket.to_string_lossy().to_string(),
			)],

			LogDir:WaterDir.join("Harness"),

			Port,

			Remove:vec!["WATER_EVENTS_STORE".to_string()],

			ServerDataDir:Harness.join("Data"),

			ServerPort,

			UserDataDir:Harness.join("User"),
		}
	}

	/// The argument vector for one server launch.
	pub fn Arguments(&self) -> Vec<String> {
		vec![
			format!("--inspect={}:{}", Host, self.Port),

			self.Entry.clone(),

			"--host".to_string(),

			Host.to_string(),

			"--extensions-dir".to_string(),

			self.ExtensionsDir.to_string_lossy().to_string(),

			"--port".to_string(),

			self.ServerPort.to_string(),

			"--without-connection-token".to_string(),

			"--user-data-dir".to_string(),

			self.UserDataDir.to_string_lossy().to_string(),

			"--server-data-dir".to_string(),

			self.ServerDataDir.to_string_lossy().to_string(),
		]
	}
}

/// Spawns the server child in `ServerRoot`.
///
/// # Errors
///
/// Returns `Node_Missing: <program>` when the node binary is not found and
/// `Node_Spawn_Failed: <message>` for any other spawn failure.
pub fn Fn(
	ServerRoot:&Path,

	Settings:&Settings,
) -> Result<super::Child::Guard, String> {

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
		use std::os::unix::process::CommandExt;

		Process.process_group(0);
	}

	let Child = Process.spawn().map_err(|Error| {
		match Error.kind() {
			std::io::ErrorKind::NotFound => {
				format!("Node_Missing: {}", Program)
			},

			_ => format!("Node_Spawn_Failed: {}", Error),
		}
	})?;

	Ok(super::Child::Guard::New(Child))
}
