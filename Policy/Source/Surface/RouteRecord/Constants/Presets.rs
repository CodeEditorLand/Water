//! # Policy::Surface::RouteRecord::Constants::Presets: PRESETS
//!
//! ## Contract
//!
//! - `MUST` keep the spec tables aligned with
//!   `Mountain/Configuration/Source/Route.rs` (`PRESETS` 23, `PROFILES` 39,
//!   `OVERLAYS` 13) and the notes (`R1`-`R43`, `120` valid combinations).

/// Named Mountain route presets, sorted by name (mirrors `Route.rs` `PRESETS`).
pub const Const:[(&str, &str, &str, &str, &str, &str); 23] = [
	(
		"Bundled",

		"Tauri",

		"Bundled",

		"CocoonNode",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	(
		"BundledVineGRPCWeb",

		"Tauri",

		"Bundled",

		"CocoonNode",

		"VineGRPCWeb",

		"Static,ExtensionHost",
	),

	("Electron", "Electron", "Desktop", "ServerNode", "ElectronIPC", "Desktop"),

	(
		"Embedded",

		"Tauri",

		"Embedded",

		"CocoonNode",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	(
		"Grove",

		"Tauri",

		"Static",

		"GroveWASM",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	(
		"GroveWeb",

		"Browser",

		"Bundled",

		"GroveWASM",

		"WebSocketDirect",

		"Static,ExtensionHost",
	),

	(
		"Headless",

		"Node",

		"None",

		"CocoonNode",

		"WebSocketDirect",

		"ExtensionHost",
	),

	(
		"HeadlessWorker",

		"Node",

		"None",

		"WebWorker",

		"WebSocketDirect",

		"Static,ExtensionHostWorker",
	),

	("IPC", "Tauri", "Bundled", "CocoonNode", "TauriChannel", "IPC"),

	("Minimal", "Tauri", "Embedded", "None", "TauriIPC", "Static"),

	("Remote", "Tauri", "RemoteWeb", "ServerNode", "ServerWS", "Static"),

	("Server", "Tauri", "Server", "ServerNode", "ServerWS", "Server"),

	("ServerBrowser", "Browser", "Server", "ServerNode", "ServerWS", "Server"),

	("ServerNode", "Node", "Server", "ServerNode", "ServerWS", "Server"),

	(
		"Sidecar",

		"Tauri",

		"Static",

		"CocoonNode",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	("Sky", "Tauri", "Sky", "CocoonNode", "TauriIPC", "Static,ExtensionHost"),

	(
		"SkyVineGRPCWeb",

		"Tauri",

		"Sky",

		"CocoonNode",

		"VineGRPCWeb",

		"Static,ExtensionHost",
	),

	("Static", "Tauri", "Static", "None", "TauriIPC", "Static"),

	(
		"VineGRPC",

		"Tauri",

		"Static",

		"CocoonNode",

		"VineGRPC",

		"Static,ExtensionHost",
	),

	(
		"VineGRPCWeb",

		"Tauri",

		"Static",

		"CocoonNode",

		"VineGRPCWeb",

		"Static,ExtensionHost",
	),

	(
		"Worker",

		"Tauri",

		"Static",

		"WebWorker",

		"TauriIPC",

		"Static,ExtensionHostWorker",
	),

	(
		"WorkerBrowser",

		"Browser",

		"Bundled",

		"WebWorker",

		"WebSocketDirect",

		"Static,ExtensionHostWorker",
	),

	(
		"WorkerVineGRPCWeb",

		"Tauri",

		"Static",

		"WebWorker",

		"VineGRPCWeb",

		"Static,ExtensionHostWorker",
	),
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
		Profiles::Const as PROFILES,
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
