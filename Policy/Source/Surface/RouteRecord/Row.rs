//! # Policy::Surface::RouteRecord::Row: Row
//!
//! ## Contract
//!
//! - `Rows() -> Vec<Row>` enumerates every named route `R1`-`R43`, the full
//!   `Shell(4) x Workbench(6) x ExtensionHost(5) x Transport(9)` combination
//!   grid (all `1080` rows; `120` valid and `960` invalid with the exact
//!   `Invalid_Route: <Field>=<value>: <reason>` invariant refusal), every
//!   Mountain `Route.rs` profile (`39`) and every `.env.Land.*` overlay (`13`).
//!   Rows are sorted by `ID` and no configuration is discarded.

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// Stable row identifier (`R1`-`R43`, `Combination/...`, `Profile/...`,
	/// `Overlay/...`).
	pub ID:String,

	/// Row kind (`Route`, `Combination`, `Profile` or `Overlay`).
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

	/// Human-readable reason or exact invariant refusal.
	pub Reason:String,

	/// Evidence source (note section, Mountain table or verification).
	pub Evidence:String,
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
	Policy_Row::Struct as Policy_Row,
	Policy_Rows::Fn as Policy_Rows,
	Rows::Fn as Rows,
};

use self::Struct as Row;
