//! # Policy::Surface::RouteRecord::Constants::Invariants: INVARIANTS
//!
//! ## Contract
//!
//! - Leaf `Constants::Invariants` of `Policy::Surface::RouteRecord`; the parent
//!   router contract applies.

/// Invariant rule texts validated for every combination and emitted into the
/// product route table.
pub const Const:[&str; 6] = [
	"Workbench=Server requires ExtensionHost=ServerNode, Transport=ServerWS, \
	 Compile=Server and Shell=Tauri, Browser or Node",
	"Workbench=Desktop requires Shell=Electron, Transport=ElectronIPC, \
	 ExtensionHost=ServerNode, CocoonNode or None and Compile=Desktop",
	"Workbench=None requires Shell=Node, ExtensionHost=CocoonNode, \
	 ExtensionHostWorker, GroveWASM or None and Transport=WebSocketDirect or \
	 None",
	"Workbench=Static, Bundled or Sky requires ExtensionHost not ServerNode; \
	 Shell=Electron is invalid",
	"Shell=Tauri requires Transport=TauriIPC, TauriChannel, TauriEvents, \
	 VineGRPC or VineGRPCWeb; TauriEvents requires Workbench=Sky",
	"Shell=Browser with Workbench=Static, Bundled or Sky requires \
	 Transport=WebSocketDirect, VineGRPCWeb or None; Shell=Node requires \
	 Transport=WebSocketDirect or None; ExtensionHost=CocoonNode requires \
	 WebSocketDirect when Transport=None",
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
		Overlays::Const as OVERLAYS,
		Presets::Const as PRESETS,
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
