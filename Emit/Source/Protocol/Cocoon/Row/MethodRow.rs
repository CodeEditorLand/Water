//! # Emit::Cocoon::Row::MethodRow: One `MainContext` method row
//!
//! ## Contract
//!
//! - Leaf `Row::MethodRow` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// One `MainContext` method row.
pub(crate) struct Struct {

	/// Non-empty classification evidence.
	pub(crate) Evidence:String,

	/// Classification kind (`Relay` or `Upstream`).
	pub(crate) Kind:String,

	/// `$` method name.
	pub(crate) Method:String,

	/// Shape name.
	pub(crate) Shape:String,

	/// Exact Water surface identity `ExtHostRPC/<Shape>`.
	pub(crate) Surface:String,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
