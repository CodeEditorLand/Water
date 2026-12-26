//! # Emit::Route::Row: One selected product/valid route row
//!
//! ## Contract
//!
//! - Leaf `Row` of `Emit::Route`; the parent router contract applies.

/// One selected product/valid route row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {

	/// Stable row identifier.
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

	/// `Valid` status.
	pub Status:String,

	/// Route state (`ProductTile` or `DriverCandidate`).
	pub State:String,

	/// Reason or evidence.
	pub Reason:String,

	/// Evidence source.
	pub Evidence:String,
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use proc_macro2::TokenStream;

use quote::quote;

use serde_json::Value;
