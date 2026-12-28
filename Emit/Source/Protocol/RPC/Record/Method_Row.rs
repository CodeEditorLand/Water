//! # Emit::RPC::Record::Method_Row: One resolved `ExtHostRPC/<Shape>/$<method>` row
//!
//! ## Contract
//!
//! - Leaf `Record::Method_Row` of `Emit::RPC`; the parent router contract
//!   applies.

/// One resolved `ExtHostRPC/<Shape>/$<method>` row.
pub(crate) struct Struct {

	/// Exact method surface name.
	pub(crate) Surface:String,

	/// Shape segment after `ExtHostRPC/`.
	pub(crate) Shape:String,

	/// Exact `$` method name.
	pub(crate) Method:String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	pub(crate) Side:String,
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;
