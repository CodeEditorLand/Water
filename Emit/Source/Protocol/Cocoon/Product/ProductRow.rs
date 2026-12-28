//! # Emit::Cocoon::Product::ProductRow: One validated `RouteState.json` product row
//!
//! ## Contract
//!
//! - Leaf `Product::ProductRow` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// One validated `RouteState.json` product row.
pub(crate) struct Struct {

	/// Whether the row is corroborated (`true` required).
	pub(crate) Corroborated:bool,

	/// Whether the row is product (`true` required).
	pub(crate) Product:bool,

	/// Ledger state (`ProductTile` required).
	pub(crate) State:String,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
