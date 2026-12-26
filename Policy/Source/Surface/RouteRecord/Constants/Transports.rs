//! # Policy::Surface::RouteRecord::Constants::Transports: TRANSPORTS
//!
//! ## Contract
//!
//! - Leaf `Constants::Transports` of `Policy::Surface::RouteRecord`; the parent
//!   router contract applies.

/// Core transport dimension values (Variants §8, plus Vine gRPC and gRPC-web).
pub const Const:[&str; 9] = [
	"ServerWS",

	"TauriIPC",

	"TauriChannel",

	"TauriEvents",

	"WebSocketDirect",

	"VineGRPC",

	"VineGRPCWeb",

	"ElectronIPC",

	"None",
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
		Profiles::Const as PROFILES,
		Shells::Const as SHELLS,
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
