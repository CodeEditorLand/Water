//! # Emit::Cocoon::Row::ShapeRow: One Water-owned `MainContext` shape metadata row
//!
//! ## Contract
//!
//! - Leaf `Row::ShapeRow` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// One Water-owned `MainContext` shape metadata row.
pub(crate) struct Struct {

	/// Whether the `RouteState.json` row is corroborated (`true` required).
	pub(crate) Corroborated:bool,

	/// Whether the `RouteState.json` row is product (`true` required).
	pub(crate) Product:bool,

	/// Shape name (`MainThread*Shape`).
	pub(crate) Shape:String,

	/// `RouteState.json` state (always `ProductTile`).
	pub(crate) State:String,

	/// Exact Water surface identity `ExtHostRPC/<Shape>`.
	pub(crate) Surface:String,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
