//! # WaterHarness::Harness::Launch: start the server under the inspector
//!
//! ## What this is
//!
//! Spawns `node --inspect=127.0.0.1:<Port> <Entry>` plus the VS Code server
//! flags in `ServerRoot` as a background child and returns a `Child::Guard`.
//! The node binary is `WATER_NODE` when set, otherwise `node` from `PATH`.
//!
//! ## Why these flags
//!
//! - `--host 127.0.0.1` binds the server to IPv4 so the harness's raw
//!   connection matches the inspector's loopback address (Node resolves
//!   `localhost` to `::1` on this host).
//! - `--extensions-dir <ServerRoot>/extensions` is the server CLI's user
//!   extension root (`serverEnvironmentService.js`); it scans
//!   `<ServerRoot>/extensions/water-probe` along with the builtins.
//! - `--port <ServerPort>` and `--without-connection-token` give the harness a
//!   known server endpoint for the `ExtHost` connection handshake.
//! - `--user-data-dir` and `--server-data-dir` keep server state under
//!   `WaterDir` instead of the user's home directory.
//! - `--extensionDevelopmentPath` and `--inspect-extensions` are **not** in the
//!   server's option table (`serverOptions`), so passing them only prints
//!   "Ignoring option ... not supported for server". The extension host debug
//!   port is sent by `ExtHost` in the ExtensionHost connection `startParams`,
//!   which is what `ExtensionHostConnection.start` turns into
//!   `--inspect=<port>`.
//!
//! On Unix the child is spawned with `process_group(0)` so the server and the
//! extension host it forks share a process group that `Child::Guard::Stop` can
//! kill as a tree.
//!
//! `--inspect` stays before the entry because it is the Node flag that opens
//! the main CDP endpoint Shock resolves; VS Code server flags sit after the
//! entry where `server-main.js` parses them.
//!
//! ## What it refuses
//!
//! - A missing node binary: `Node_Missing`.
//! - Any other spawn failure: `Node_Spawn_Failed: <reason>`.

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

		let Socket = WaterDir.join("Harness").join("events.sock");

		Self {
			Entry:Entry.to_string(),

			ExtensionsDir:ServerRoot.join("extensions"),

			Environment:vec![(
				"WATER_EVENTS_SOCK".to_string(),
				Socket.to_string_lossy().to_string(),
			)],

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

	Process
		.args(Settings.Arguments())
		.current_dir(ServerRoot)
		.stdin(Stdio::null())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit());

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
