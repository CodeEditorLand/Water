//! # Policy::Surface::RouteRecord::Policy_Row: Policy_Row
//!
//! ## Contract
//!
//! - `Policy_Rows() -> Vec<Policy_Row>` projects every record row into a Policy
//!   route row with `Strategy`, `Reason`, `Witness`, `Evidence` and a
//!   deterministic SHA-256 `Digest`.

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Stable row identifier.
	pub ID:String,

	/// Row kind.
	pub Kind:String,

	/// Route/preset name.
	pub Route:String,

	/// Shell dimension value.
	pub Shell:String,

	/// Workbench dimension value.
	pub Workbench:String,

	/// Extension-host dimension value.
	pub ExtensionHost:String,

	/// Transport dimension value.
	pub Transport:String,

	/// Compile flavours (comma separated).
	pub Compile:String,

	/// `Valid`, `Invalid` or `Gate`.
	pub Status:String,

	/// Policy strategy (`Fuzz` for valid rows, `Skip` for gated/invalid rows).
	pub Strategy:String,

	/// Reason or exact invariant refusal.
	pub Reason:String,

	/// Deterministic witness labels.
	pub Witness:Vec<String>,

	/// Evidence source.
	pub Evidence:String,

	/// SHA-256 digest of this row excluding `Digest`.
	pub Digest:String,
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
use crate::Surface::RouteRecord::Invariants::Fn as Invariants;
use crate::Surface::RouteRecord::Combination::Preset::Fn as Preset;
use crate::Surface::RouteRecord::Combination::Compile_For::Fn as Compile_For;
use crate::Surface::RouteRecord::Combination::Validate_Combination::Fn as Validate_Combination;
use crate::Surface::RouteRecord::Named_Rows::Fn as Named_Rows;
use crate::Surface::RouteRecord::Rows::Fn as Rows;
use crate::Surface::RouteRecord::Policy_Rows::Fn as Policy_Rows;
use crate::Surface::RouteRecord::Document::Fn as Document;
