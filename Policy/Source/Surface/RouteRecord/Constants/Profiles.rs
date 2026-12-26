//! # Policy::Surface::RouteRecord::Constants::Profiles: PROFILES
//!
//! ## Contract
//!
//! - `MUST` keep the spec tables aligned with
//!   `Mountain/Configuration/Source/Route.rs` (`PRESETS` 23, `PROFILES` 39,
//!   `OVERLAYS` 13) and the notes (`R1`-`R43`, `120` valid combinations).

/// Every existing and proposed build profile mapped onto a preset (mirrors
/// `Route.rs` `PROFILES`; none discarded).
pub const Const:[(&str, &str); 39] = [
	("bundler-preparation", "Bundled"),

	("debug", "Sidecar"),

	("debug-bundled-all", "Bundled"),

	("debug-browser-bundled", "WorkerBrowser"),

	("debug-electron", "Electron"),

	("debug-electron-bundled", "Electron"),

	("debug-mountain", "Sidecar"),

	("debug-sessions-bundled", "Bundled"),

	("debug-workbench-bundled", "Bundled"),

	("production", "Sidecar"),

	("release", "Sidecar"),

	("web-browser", "ServerBrowser"),

	("oxc-bundle", "Bundled"),

	("swc-bundle", "Bundled"),

	("debug-bundled", "Bundled"),

	("debug-embedded", "Embedded"),

	("debug-headless", "Headless"),

	("debug-ipc", "IPC"),

	("debug-minimal", "Minimal"),

	("debug-remote", "Remote"),

	("debug-server", "Server"),

	("debug-sidecar", "Sidecar"),

	("debug-sky", "Sky"),

	("debug-static", "Static"),

	("debug-vine-grpc", "VineGRPC"),

	("debug-vine-grpc-web", "VineGRPCWeb"),

	("debug-worker", "Worker"),

	("production-bundled", "Bundled"),

	("production-embedded", "Embedded"),

	("production-headless", "Headless"),

	("production-ipc", "IPC"),

	("production-minimal", "Minimal"),

	("production-remote", "Remote"),

	("production-server", "Server"),

	("production-sidecar", "Sidecar"),

	("production-sky", "Sky"),

	("production-worker", "Worker"),

	("release-embedded", "Embedded"),

	("release-ipc", "IPC"),
];

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::Surface::RouteRecord::{
	Combination::{
		Compile_For::Fn as Compile_For,
		Preset::Fn as Preset,
		Validate_Combination::Fn as Validate_Combination,
	},
	Constants::{
		Extension_Hosts::Const as EXTENSION_HOSTS,
		Invariants::Const as INVARIANTS,
		Overlays::Const as OVERLAYS,
		Presets::Const as PRESETS,
		Shells::Const as SHELLS,
		Transports::Const as TRANSPORTS,
		Workbenches::Const as WORKBENCHES,
	},
	Document::Fn as Document,
	Invariants::Fn as Invariants,
	Named_Rows::Fn as Named_Rows,
	Policy_Row::Struct as Policy_Row,
	Policy_Rows::Fn as Policy_Rows,
	Row::Struct as Row,
	Rows::Fn as Rows,
};
