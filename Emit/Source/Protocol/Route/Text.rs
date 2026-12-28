//! # Emit::Route::Text: Reads one required non-empty string field from a route row
//!
//! ## Contract
//!
//! - Leaf `Text` of `Emit::Route`; the parent router contract applies.

/// Reads one required non-empty string field from a route row.
pub(crate) fn Fn<'A>(
	Row:&'A Value,

	Name:&str,

	Prefix:&str,
) -> Result<&'A str, String> {

	Row.get(Name)
		.and_then(Value::as_str)
		.filter(|Item| !Item.trim().is_empty())
		.ok_or_else(|| format!("RouteState_Invalid:{}:{}", Prefix, Name))
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use proc_macro2::TokenStream;

use quote::quote;

use serde_json::Value;

use crate::Route::Row::Struct as Row;
