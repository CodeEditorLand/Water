//! # Policy::Surface::RouteRecord::Combination::Compile_For: Compile_For
//!
//! ## Contract
//!
//! - Leaf `Combination::Compile_For` of `Policy::Surface::RouteRecord`; the
//!   parent router contract applies.

pub(in crate::Surface::RouteRecord) fn Fn(
	_Shell:&str,

	Workbench:&str,

	ExtensionHost:&str,

	Transport:&str,
) -> String {

	match Workbench {
		"Server" => "Server".to_string(),

		"Desktop" => "Desktop".to_string(),

		"None" => {
			if ExtensionHost == "WebWorker" {
				"Static,ExtensionHostWorker".to_string()
			} else {
				"ExtensionHost".to_string()
			}
		},

		"Static" | "Bundled" | "Sky" => {
			if ExtensionHost == "None" {
				"Static".to_string()
			} else if ExtensionHost == "WebWorker" {
				"Static,ExtensionHostWorker".to_string()
			} else if ExtensionHost == "ServerNode" {
				"Server".to_string()
			} else if Transport == "TauriChannel" {
				"IPC".to_string()
			} else {
				"Static,ExtensionHost".to_string()
			}
		},

		_ => "Static".to_string(),
	}
}

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::Surface::RouteRecord::{
	Combination::{
		Preset::Fn as Preset,
		Validate_Combination::Fn as Validate_Combination,
	},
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
