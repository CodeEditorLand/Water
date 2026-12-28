//! # Emit::RPC::Digest::Digest: Deterministic SHA-256 hex digest over the sorted rows
//!
//! ## Contract
//!
//! - Leaf `Digest::Digest` of `Emit::RPC`; the parent router contract applies.

/// Deterministic SHA-256 hex digest over the sorted rows.
pub fn Fn(Rows:&[Row]) -> String {

	let List = Rows
		.iter()
		.map(|Row| {
			format!(
				"{}|{}|{}|{}|{}|{}|{}",

				Row.Surface,

				Row.Shape,

				Row.Side,

				Row.Tile,

				Row.Match,

				Row.Provider,

				Row.State
			)
		})
		.collect::<Vec<_>>()
		.join("\n");

	Hosted::Digest::Bytes::Fn(List.as_bytes())
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::TokenStream;

use quote::quote;

use crate::RPC::Row::Struct as Row;
