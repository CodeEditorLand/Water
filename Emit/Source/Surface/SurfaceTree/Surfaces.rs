//! # Emit::SurfaceTree::Surfaces: Returns the sorted unique exact `id` and canonical `surface` identities from `<WaterDir>/SurfaceTable.json`
//!
//! ## Contract
//!
//! - Leaf `Surfaces` of `Emit::SurfaceTree`; the parent router contract applies.

/// Returns the sorted unique exact `id` and canonical `surface` identities
/// from `<WaterDir>/SurfaceTable.json`.
///
/// # Errors
///
/// Returns `SurfaceTable_Missing` or `SurfaceTable_Invalid` when the shared
/// table is absent or malformed.
pub fn Fn(WaterDir:&Path) -> Result<Vec<String>, String> {
	let Rows = Read_Rows(WaterDir)?;

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for Row in Rows {
		Out.insert(Row.ID);

		Out.insert(Row.Surface);
	}

	Ok(Out.into_iter().collect())
}

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use Syntactic::TypeScript::Machine;

use crate::SurfaceTree::Read::Read_Rows::Fn as Read_Rows;
use crate::SurfaceTree::Read::Row::Struct as Row;
