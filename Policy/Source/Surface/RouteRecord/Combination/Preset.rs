//! # Policy::Surface::RouteRecord::Combination::Preset: Preset
//!
//! ## Contract
//!
//! - Leaf `Combination::Preset` of `Policy::Surface::RouteRecord`; the parent
//!   router contract applies.

pub(in crate::Surface::RouteRecord) fn Fn(
	Name:&str,
) -> Option<(
	&'static str,

	&'static str,

	&'static str,

	&'static str,

	&'static str,
)> {

	PRESETS
		.iter()
		.find(|Row| Row.0 == Name)
		.map(|Row| (Row.1, Row.2, Row.3, Row.4, Row.5))
}

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::Surface::RouteRecord::{
	Combination::{
		Compile_For::Fn as Compile_For,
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
