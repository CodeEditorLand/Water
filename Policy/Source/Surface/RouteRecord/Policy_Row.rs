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
	Invariants::Fn as Invariants,
	Named_Rows::Fn as Named_Rows,
	Policy_Rows::Fn as Policy_Rows,
	Row::Struct as Row,
	Rows::Fn as Rows,
};
