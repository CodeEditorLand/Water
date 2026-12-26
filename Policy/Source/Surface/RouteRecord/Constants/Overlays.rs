//! # Policy::Surface::RouteRecord::Constants::Overlays: OVERLAYS
//!
//! ## Contract
//!
//! - `MUST` keep the spec tables aligned with
//!   `Mountain/Configuration/Source/Route.rs` (`PRESETS` 23, `PROFILES` 39,
//!   `OVERLAYS` 13) and the notes (`R1`-`R43`, `120` valid combinations).

/// Every `.env.Land.*` overlay (mirrors `Route.rs` `OVERLAYS`; route-relevant
/// maps to a preset, tier-only leaves the route unchanged).
pub const Const:[(&str, Option<&str>); 13] = [
	("Bundled", Some("Bundled")),

	("Diagnostics", None),

	("Extensions", None),

	("Full", None),

	("Node", None),

	("NodeFirst", None),

	("PostHog", None),

	("Production", None),

	("Production.Node", None),

	("Production.Shim", None),

	("RustOnly", None),

	("Shim", None),

	("Telemetry", None),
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
