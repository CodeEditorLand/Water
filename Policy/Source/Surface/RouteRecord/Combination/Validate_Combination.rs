//! # Policy::Surface::RouteRecord::Combination::Validate_Combination: Validate_Combination
//!
//! ## Contract
//!
//! - Leaf `Combination::Validate_Combination` of
//!   `Policy::Surface::RouteRecord`; the parent router contract applies.

pub(in crate::Surface::RouteRecord) fn Fn(
	Shell:&str,

	Workbench:&str,

	ExtensionHost:&str,

	Transport:&str,
) -> Result<(), String> {

	if Workbench == "Server" {
		if ExtensionHost != "ServerNode" {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=Server requires \
				 ExtensionHost=ServerNode",
				ExtensionHost
			));
		}

		if Transport != "ServerWS" {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=Server requires \
				 Transport=ServerWS",
				Transport
			));
		}

		if !matches!(Shell, "Tauri" | "Browser" | "Node") {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Server requires Shell=Tauri, \
				 Browser or Node",
				Shell
			));
		}

		return Ok(());
	}

	if Workbench == "Desktop" {
		if Shell != "Electron" {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Desktop requires \
				 Shell=Electron",
				Shell
			));
		}

		if Transport != "ElectronIPC" {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=Desktop requires \
				 Transport=ElectronIPC",
				Transport
			));
		}

		if !matches!(ExtensionHost, "ServerNode" | "CocoonNode" | "None") {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=Desktop requires \
				 ExtensionHost=ServerNode, CocoonNode or None",
				ExtensionHost
			));
		}

		return Ok(());
	}

	if Workbench == "None" {
		if Shell != "Node" {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=None requires Shell=Node \
				 (headless)",
				Shell
			));
		}

		if ExtensionHost == "ServerNode" {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=None requires \
				 ExtensionHost=CocoonNode, ExtensionHostWorker, GroveWASM or \
				 None",
				ExtensionHost
			));
		}

		if !matches!(Transport, "WebSocketDirect" | "None") {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=None requires \
				 Transport=WebSocketDirect or None",
				Transport
			));
		}

		return Ok(());
	}

	if matches!(Workbench, "Static" | "Bundled" | "Sky") {
		if Shell == "Electron" {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench={} cannot use Shell=Electron",

				Shell, Workbench
			));
		}

		if ExtensionHost == "ServerNode" {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench={} cannot use \
				 ExtensionHost=ServerNode",
				ExtensionHost, Workbench
			));
		}

		if Shell == "Tauri" {
			if !matches!(
				Transport,

				"TauriIPC"
					| "TauriChannel"
					| "TauriEvents"
					| "VineGRPC"
					| "VineGRPCWeb"
			) {
				return Err(format!(
					"Invalid_Route: Transport={}: Shell=Tauri requires \
					 Transport=TauriIPC, TauriChannel, TauriEvents, VineGRPC \
					 or VineGRPCWeb",
					Transport
				));
			}

			if Transport == "TauriEvents" && Workbench != "Sky" {
				return Err(format!(
					"Invalid_Route: Transport=TauriEvents: legacy TauriEvents \
					 requires Workbench=Sky (got Workbench={})",
					Workbench
				));
			}

			return Ok(());
		}

		if Shell == "Browser" {
			if !matches!(Transport, "WebSocketDirect" | "VineGRPCWeb" | "None")

			{
				return Err(format!(
					"Invalid_Route: Transport={}: Shell=Browser requires \
					 Transport=WebSocketDirect, VineGRPCWeb or None",
					Transport
				));
			}

			if ExtensionHost == "CocoonNode" && Transport == "None" {
				return Err(
					"Invalid_Route: Transport=None: ExtensionHost=CocoonNode \
					 requires Transport=WebSocketDirect"
						.into(),
				);
			}

			return Ok(());
		}

		if Shell == "Node" {
			if !matches!(Transport, "WebSocketDirect" | "None") {
				return Err(format!(
					"Invalid_Route: Transport={}: Shell=Node requires \
					 Transport=WebSocketDirect or None",
					Transport
				));
			}

			if ExtensionHost == "CocoonNode" && Transport == "None" {
				return Err(
					"Invalid_Route: Transport=None: ExtensionHost=CocoonNode \
					 requires Transport=WebSocketDirect"
						.into(),
				);
			}

			return Ok(());
		}
	}

	Err(format!(
		"Invalid_Route: Shell={}: Workbench={} has no valid route",

		Shell, Workbench
	))
}

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::Surface::RouteRecord::{
	Combination::{Compile_For::Fn as Compile_For, Preset::Fn as Preset},
	Constants::{
		Extension_Hosts::Const as EXTENSION_HOSTS,
		Invariants::Const as INVARIANTS,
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
