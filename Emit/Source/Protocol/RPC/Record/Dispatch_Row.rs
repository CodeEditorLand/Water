//! # Emit::RPC::Record::Dispatch_Row: One resolved `MainThread*Shape` dispatch row
//!
//! ## Contract
//!
//! - Leaf `Record::Dispatch_Row` of `Emit::RPC`; the parent router contract
//!   applies.

/// One resolved `MainThread*Shape` dispatch row.
pub(crate) struct Struct {

	/// Exact method surface name.
	pub(crate) Surface:String,

	/// `MainThread*Shape` interface name.
	pub(crate) Shape:String,

	/// Exact `$` method name.
	pub(crate) Method:String,
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;
