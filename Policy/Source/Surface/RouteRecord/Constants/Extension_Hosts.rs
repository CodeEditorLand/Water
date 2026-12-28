//! # Policy::Surface::RouteRecord::Constants::Extension_Hosts: EXTENSION_HOSTS
//!
//! ## Contract
//!
//! - Leaf `Constants::Extension_Hosts` of `Policy::Surface::RouteRecord`; the
//!   parent router contract applies.

/// Core extension-host dimension values (Variants §8).
pub const Const:[&str; 5] =
	["ServerNode", "CocoonNode", "GroveWASM", "WebWorker", "None"];

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::Surface::RouteRecord::{
	Combination::{
		Compile_For::Fn as Compile_For,
		Preset::Fn as Preset,
		Validate_Combination::Fn as Validate_Combination,
	},
	Constants::{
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
