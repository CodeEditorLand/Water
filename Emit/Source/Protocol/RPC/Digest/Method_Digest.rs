//! # Emit::RPC::Digest::Method_Digest: Deterministic SHA-256 hex digest over the method rows
//!
//! ## Contract
//!
//! - Leaf `Digest::Method_Digest` of `Emit::RPC`; the parent router contract applies.

/// Deterministic SHA-256 hex digest over the method rows.
pub(crate) fn Fn(Rows:&[Method_Row]) -> String {
	let List = Rows
		.iter()
		.map(|Row| {
			format!("{}|{}|{}|{}", Row.Surface, Row.Shape, Row.Method, Row.Side)
		})
		.collect::<Vec<_>>()
		.join("\n");

	Hosted::Digest::Bytes::Fn(List.as_bytes())
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Digest::Digest::Fn as Digest;
use crate::RPC::Record::Method_Row::Struct as Method_Row;
use crate::RPC::Row::Struct as Row;
