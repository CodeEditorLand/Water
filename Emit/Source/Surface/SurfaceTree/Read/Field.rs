//! # Emit::SurfaceTree::Read::Field: Reads a required string field from a surface row
//!
//! ## Contract
//!
//! - Leaf `Read::Field` of `Emit::SurfaceTree`; the parent router contract
//!   applies.

/// Reads a required string field from a surface row.
pub(crate) fn Fn(Row:&Value, Name:&str) -> Result<String, String> {

	Row.get(Name)
		.and_then(Value::as_str)
		.map(str::to_string)
		.ok_or_else(|| format!("SurfaceTable_Invalid:{}", Name))
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

use Syntactic::TypeScript::Machine;

use crate::SurfaceTree::Read::Row::Struct as Row;
