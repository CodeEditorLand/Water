//! # Emit::Tables::Tables: All optional typed tables read from a Water directory
//!
//! ## Contract
//!
//! - Leaf `Tables` of `Emit::Tables`; the parent router contract applies.

pub mod Retain_Product;

pub mod Surfaces;

/// All optional typed tables read from a Water directory.
pub struct Struct {

	/// Optional policy rows.
	pub(crate) Policy:Option<Vec<PolicyRow>>,

	/// Optional protocol summary.
	pub(crate) Protocol:Option<Protocol>,

	/// Optional shortcut entry rows.
	pub(crate) Shortcuts:Option<Vec<ShortcutRow>>,

	/// Optional UI scenarios.
	pub(crate) UI:Option<UI>,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::Tables::Row::{
	PolicyRow::Struct as PolicyRow,
	Protocol::Struct as Protocol,
	ShortcutRow::Struct as ShortcutRow,
	UI::Struct as UI,
};
