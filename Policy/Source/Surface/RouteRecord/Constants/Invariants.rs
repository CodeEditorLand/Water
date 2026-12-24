//! # Policy::Surface::RouteRecord::Constants::Invariants: INVARIANTS
//!
//! ## Contract
//!
//! - Leaf `Constants::Invariants` of `Policy::Surface::RouteRecord`; the parent router contract applies.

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
use crate::Surface::RouteRecord::Constants::Shells::Const as SHELLS;
use crate::Surface::RouteRecord::Constants::Workbenches::Const as WORKBENCHES;
use crate::Surface::RouteRecord::Constants::Extension_Hosts::Const as EXTENSION_HOSTS;
use crate::Surface::RouteRecord::Constants::Transports::Const as TRANSPORTS;
use crate::Surface::RouteRecord::Constants::Presets::Const as PRESETS;
use crate::Surface::RouteRecord::Constants::Profiles::Const as PROFILES;
use crate::Surface::RouteRecord::Constants::Overlays::Const as OVERLAYS;
use crate::Surface::RouteRecord::Row::Struct as Row;
use crate::Surface::RouteRecord::Policy_Row::Struct as Policy_Row;
use crate::Surface::RouteRecord::Invariants::Fn as Invariants;
use crate::Surface::RouteRecord::Combination::Preset::Fn as Preset;
use crate::Surface::RouteRecord::Combination::Compile_For::Fn as Compile_For;
use crate::Surface::RouteRecord::Combination::Validate_Combination::Fn as Validate_Combination;
use crate::Surface::RouteRecord::Named_Rows::Fn as Named_Rows;
use crate::Surface::RouteRecord::Rows::Fn as Rows;
use crate::Surface::RouteRecord::Policy_Rows::Fn as Policy_Rows;
use crate::Surface::RouteRecord::Document::Fn as Document;
