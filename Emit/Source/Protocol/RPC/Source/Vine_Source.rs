//! # Emit::RPC::Source::Vine_Source: Renders Vine's `Configuration/Generated/RPC.rs`
//!
//! ## Contract
//!
//! - Leaf `Source::Vine_Source` of `Emit::RPC`; the parent router contract applies.

/// Renders Vine's `Configuration/Generated/RPC.rs`.
pub fn Fn(Rows:&[Row]) -> Result<String, String> {
	Source(Rows, VINE_HEADER)
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use proc_macro2::TokenStream;
use quote::quote;

use crate::RPC::Row::Struct as Row;
use crate::RPC::Source::Source::Fn as Source;
use crate::RPC::Header::Vine_Header::Const as VINE_HEADER;
