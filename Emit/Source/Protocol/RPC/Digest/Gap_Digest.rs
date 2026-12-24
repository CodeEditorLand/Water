//! # Emit::RPC::Digest::Gap_Digest: Deterministic SHA-256 hex digest over the gap rows
//!
//! ## Contract
//!
//! - Leaf `Digest::Gap_Digest` of `Emit::RPC`; the parent router contract applies.

/// Deterministic SHA-256 hex digest over the gap rows.
pub(crate) fn Fn(Rows:&[Gap_Row]) -> String {
	let List = Rows
		.iter()
		.map(|Row| format!("{}|{}|{}", Row.Surface, Row.Shape, Row.Reason))
		.collect::<Vec<_>>()
		.join("\n");

	Hosted::Digest::Bytes::Fn(List.as_bytes())
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Digest::Digest::Fn as Digest;
use crate::RPC::Record::Gap_Row::Struct as Gap_Row;
use crate::RPC::Row::Struct as Row;
