//! # Emit::Route::Empty: Returns an empty selection used when the ledger carries no `routes` section
//!
//! ## Contract
//!
//! - Leaf `Empty` of `Emit::Route`; the parent router contract applies.

/// Returns an empty selection used when the ledger carries no `routes`
/// section.
pub(crate) fn Fn() -> Selection {

	Selection {
		Rows:Vec::new(),

		Invariants:Vec::new(),

		Total:0,

		Invalid:0,

		Routes:0,

		Combinations:0,

		Combinations_Valid:0,

		Combinations_Invalid:0,

		Profiles:0,

		Overlays:0,

		Valid:0,

		Gate:0,
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use proc_macro2::TokenStream;

use quote::quote;

use serde_json::Value;

use crate::Route::Selection::Struct as Selection;
