//! # Policy::Surface::RouteRecord::Constants::Transports: TRANSPORTS
//!
//! ## Contract
//!
//! - Leaf `Constants::Transports` of `Policy::Surface::RouteRecord`; the parent router contract applies.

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
use crate::Surface::RouteRecord::Constants::Shells::Const as SHELLS;
use crate::Surface::RouteRecord::Constants::Workbenches::Const as WORKBENCHES;
use crate::Surface::RouteRecord::Constants::Extension_Hosts::Const as EXTENSION_HOSTS;
use crate::Surface::RouteRecord::Constants::Invariants::Const as INVARIANTS;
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
