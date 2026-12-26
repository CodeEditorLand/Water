//! # Emit::Route::Selection: Validated route selection for the product route table
//!
//! ## Contract
//!
//! - Leaf `Selection` of `Emit::Route`; the parent router contract applies.

/// Validated route selection for the product route table.
pub struct Struct {

	/// Selected product/valid rows sorted by `ID`.
	pub Rows:Vec<Row>,

	/// Sorted unique invariant refusal reasons from invalid combinations.
	pub Invariants:Vec<String>,

	/// Total route rows present in the ledger.
	pub Total:usize,

	/// Number of invalid route rows present in the ledger.
	pub Invalid:usize,

	/// Number of `Route` rows present in the ledger.
	pub Routes:usize,

	/// Number of `Combination` rows present in the ledger.
	pub Combinations:usize,

	/// Number of valid `Combination` rows present in the ledger.
	pub Combinations_Valid:usize,

	/// Number of invalid `Combination` rows present in the ledger.
	pub Combinations_Invalid:usize,

	/// Number of `Profile` rows present in the ledger.
	pub Profiles:usize,

	/// Number of `Overlay` rows present in the ledger.
	pub Overlays:usize,

	/// Number of `Valid` rows present in the ledger.
	pub Valid:usize,

	/// Number of `Gate` rows present in the ledger.
	pub Gate:usize,
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use proc_macro2::TokenStream;

use quote::quote;

use serde_json::Value;

use crate::Route::Row::Struct as Row;
