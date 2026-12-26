//! # Emit::SurfaceTree::Read::Flag: Reads a required boolean field from a surface row
//!
//! ## Contract
//!
//! - Leaf `Read::Flag` of `Emit::SurfaceTree`; the parent router contract
//!   applies.

/// Reads a required boolean field from a surface row.
pub(crate) fn Fn(Row:&Value, Name:&str) -> Result<bool, String> {

	Row.get(Name)
		.and_then(Value::as_bool)
		.ok_or_else(|| format!("SurfaceTable_Invalid:{}", Name))
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::SurfaceTree::Read::Row::Struct as Row;
