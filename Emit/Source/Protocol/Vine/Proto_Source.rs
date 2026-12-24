//! # Emit::Vine::Proto_Source: Renders `Water.proto` from explicit rows only (no source lookup)
//!
//! ## Contract
//!
//! - Leaf `Proto_Source` of `Emit::Vine`; the parent router contract applies.

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use crate::RPC::Row::Struct as Row;

use crate::Vine::Shape::Collect::Fn as Collect;
use crate::Vine::Render::Fn as Render;

/// Renders `Water.proto` from explicit rows only (no source lookup).
pub fn Fn(Rows:&[Row]) -> Result<String, String> {
	let Entries = Collect(Rows)?;

	let Source:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	Ok(Render(&Entries, &Source))
}
