//! # Policy::Surface::RouteRecord::Invariants: Invariants
//!
//! ## Contract
//!
//! - `Invariants() -> &'static [&'static str]` returns the invariant rule texts
//!   used by the combination validator and emitted route table.

pub fn Fn() -> &'static [&'static str] { &INVARIANTS }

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
		Transports::Const as TRANSPORTS,
		Workbenches::Const as WORKBENCHES,
	},
	Document::Fn as Document,
	Named_Rows::Fn as Named_Rows,
	Policy_Row::Struct as Policy_Row,
	Policy_Rows::Fn as Policy_Rows,
	Row::Struct as Row,
	Rows::Fn as Rows,
};
