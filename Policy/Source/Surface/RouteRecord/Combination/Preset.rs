//! # Policy::Surface::RouteRecord::Combination::Preset: Preset
//!
//! ## Contract
//!
//! - Leaf `Combination::Preset` of `Policy::Surface::RouteRecord`; the parent router contract applies.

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
use crate::Surface::RouteRecord::Combination::Compile_For::Fn as Compile_For;
use crate::Surface::RouteRecord::Combination::Validate_Combination::Fn as Validate_Combination;
use crate::Surface::RouteRecord::Named_Rows::Fn as Named_Rows;
use crate::Surface::RouteRecord::Rows::Fn as Rows;
use crate::Surface::RouteRecord::Policy_Rows::Fn as Policy_Rows;
use crate::Surface::RouteRecord::Document::Fn as Document;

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
