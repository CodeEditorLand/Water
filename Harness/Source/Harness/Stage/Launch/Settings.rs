//! # Harness::Harness::Stage::Launch::Settings: Settings
//!
//! ## Contract
//!
//! - Leaf `Settings` of `Harness::Harness::Stage::Launch`; the parent router
//!   contract applies.

/// The server launch settings.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Entry file relative to Rest's built `ServerRoot` (`serve.js` or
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

pub mod Arguments;

pub mod New;

use std::path::PathBuf;
