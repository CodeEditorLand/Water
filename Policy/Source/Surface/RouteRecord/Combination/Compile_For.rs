//! # Policy::Surface::RouteRecord::Combination::Compile_For: Compile_For
//!
//! ## Contract
//!
//! - Leaf `Combination::Compile_For` of `Policy::Surface::RouteRecord`; the parent router contract applies.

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
use crate::Surface::RouteRecord::Constants::Shells::Const as SHELLS;
use crate::Surface::RouteRecord::Constants::Workbenches::Const as WORKBENCHES;
use crate::Surface::RouteRecord::Constants::Extension_Hosts::Const as EXTENSION_HOSTS;
use crate::Surface::RouteRecord::Constants::Transports::Const as TRANSPORTS;
use crate::Surface::RouteRecord::Constants::Invariants::Const as INVARIANTS;
use crate::Surface::RouteRecord::Constants::Presets::Const as PRESETS;
use crate::Surface::RouteRecord::Constants::Profiles::Const as PROFILES;
use crate::Surface::RouteRecord::Constants::Overlays::Const as OVERLAYS;
use crate::Surface::RouteRecord::Row::Struct as Row;
use crate::Surface::RouteRecord::Policy_Row::Struct as Policy_Row;
use crate::Surface::RouteRecord::Invariants::Fn as Invariants;
use crate::Surface::RouteRecord::Combination::Preset::Fn as Preset;
use crate::Surface::RouteRecord::Combination::Validate_Combination::Fn as Validate_Combination;
use crate::Surface::RouteRecord::Named_Rows::Fn as Named_Rows;
use crate::Surface::RouteRecord::Rows::Fn as Rows;
use crate::Surface::RouteRecord::Policy_Rows::Fn as Policy_Rows;
use crate::Surface::RouteRecord::Document::Fn as Document;
