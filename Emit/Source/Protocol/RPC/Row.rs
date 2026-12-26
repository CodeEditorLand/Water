//! # Emit::RPC::Row: One resolved `ExtHostRPC/*` surface row shared by both Element trees
//!
//! ## Contract
//!
//! - Leaf `Row` of `Emit::RPC`; the parent router contract applies.

/// One resolved `ExtHostRPC/*` surface row shared by both Element trees.
#[derive(Clone)]
pub struct Struct {

	/// Exact surface name (`ExtHostRPC/<Shape>`).
	pub Surface:String,

	/// Shape segment after `ExtHostRPC/`.
	pub Shape:String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	pub Side:String,

	/// Tile id.
	pub Tile:String,

	/// Match kind.
	pub Match:String,

	/// Dispatch provider.
	pub Provider:String,

	/// Row state.
	pub State:String,
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;
