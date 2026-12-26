//! # Emit::Cocoon::Row::ShapeRow: One `MainContext` shape row
//!
//! ## Contract
//!
//! - Leaf `Row::ShapeRow` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// One `MainContext` shape row.
pub(crate) struct Struct {

	/// Sorted `$` methods declared on the shape.
	pub(crate) Methods:Vec<String>,

	/// Number of methods classified `Relay` on this shape.
	pub(crate) Relay:usize,

	/// Shape name (`MainThread*Shape`).
	pub(crate) Shape:String,

	/// `RouteState.json` state (always `ProductTile`).
	pub(crate) State:String,

	/// Exact Water surface identity `ExtHostRPC/<Shape>`.
	pub(crate) Surface:String,

	/// Number of methods classified `Upstream` on this shape.
	pub(crate) Upstream:usize,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
