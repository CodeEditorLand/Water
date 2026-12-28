//! # Emit::Tables::Row::UIRow: One UI scenario row
//!
//! ## Contract
//!
//! - Leaf `Row::UIRow` of `Emit::Tables`; the parent router contract applies.

/// One UI scenario row.
pub(crate) struct Struct {

	/// Command id the scenario drives.
	pub(crate) Command:String,

	/// Optional menu container.
	pub(crate) Container:Option<String>,

	/// Unique scenario id.
	pub(crate) ID:String,

	/// Scenario kind (`command`, `menu` or `view`).
	pub(crate) Kind:String,

	/// Optional menu id.
	pub(crate) Menu:Option<String>,

	/// Optional title or `when` clause.
	pub(crate) Title:Option<String>,

	/// Optional view id.
	pub(crate) View:Option<String>,
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
