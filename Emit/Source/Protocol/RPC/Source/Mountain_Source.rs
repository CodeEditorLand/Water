//! # Emit::RPC::Source::Mountain_Source: Renders Mountain's `Configuration/Generated/Water/RPC.rs` with an empty shape-method map
//!
//! ## Contract
//!
//! - Leaf `Source::Mountain_Source` of `Emit::RPC`; the parent router contract
//!   applies.

/// Renders Mountain's `Configuration/Generated/Water/RPC.rs` with an empty
/// shape-method map.
pub fn Fn(Rows:&[Row]) -> Result<String, String> {

	let Shape_Methods:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	Mountain_Source_With(Rows, &Shape_Methods)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;

use crate::RPC::{
	Row::Struct as Row,
	Source::Mountain_Source_With::Fn as Mountain_Source_With,
};
