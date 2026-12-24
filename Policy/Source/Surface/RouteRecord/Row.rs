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
use crate::Surface::RouteRecord::Policy_Row::Struct as Policy_Row;
use crate::Surface::RouteRecord::Invariants::Fn as Invariants;
use crate::Surface::RouteRecord::Combination::Preset::Fn as Preset;
use crate::Surface::RouteRecord::Combination::Compile_For::Fn as Compile_For;
use crate::Surface::RouteRecord::Combination::Validate_Combination::Fn as Validate_Combination;
use crate::Surface::RouteRecord::Named_Rows::Fn as Named_Rows;
use crate::Surface::RouteRecord::Rows::Fn as Rows;
use crate::Surface::RouteRecord::Policy_Rows::Fn as Policy_Rows;
use crate::Surface::RouteRecord::Document::Fn as Document;
use self::Struct as Row;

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
