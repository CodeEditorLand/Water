//! # Emit::Cocoon::Surfaces: Returns the sorted `ExtHostRPC/<Shape>` surfaces declared by `<WaterDir>/Protocol.json` so `Emit::Fn` can gate them befo
//!
//! ## Contract
//!
//! - Leaf `Surfaces` of `Emit::Cocoon`; the parent router contract applies.

/// Returns the sorted `ExtHostRPC/<Shape>` surfaces declared by
/// `<WaterDir>/Protocol.json` so `Emit::Fn` can gate them before any write.
///
/// # Errors
///
/// Returns `Protocol_Missing` or `Protocol_Invalid:<reason>` when the protocol
/// is absent or malformed.
pub fn Fn(WaterDir:&Path) -> Result<Vec<String>, String> {

	let Shapes = Read_Protocol(WaterDir)?;

	let Surfaces:BBTreeSet<String> = Shapes
		.iter()
		.map(|(Shape, _)| format!("ExtHostRPC/{}", Shape))
		.collect();

	Ok(Surfaces.into_iter().collect())
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use crate::Cocoon::Protocol::Read_Protocol::Fn as Read_Protocol;
