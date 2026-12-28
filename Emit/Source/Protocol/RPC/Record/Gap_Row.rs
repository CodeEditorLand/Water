//! # Emit::RPC::Record::Gap_Row: One explicit `MainThread*Shape` gap row with no dispatch rows
//!
//! ## Contract
//!
//! - Leaf `Record::Gap_Row` of `Emit::RPC`; the parent router contract applies.

/// One explicit `MainThread*Shape` gap row with no dispatch rows.
pub(crate) struct Struct {

	/// Exact shape surface name (`ExtHostRPC/<Shape>`).
	pub(crate) Surface:String,

	/// `MainThread*Shape` interface name.
	pub(crate) Shape:String,

	/// Explicit gap reason (`EmptyShapeMethods`, `MissingShapeMethods` or
	/// `NoDispatchRows`).
	pub(crate) Reason:String,
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;
