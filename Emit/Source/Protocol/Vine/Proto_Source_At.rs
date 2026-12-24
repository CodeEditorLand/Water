//! # Emit::Vine::Proto_Source_At: Renders `Water.proto` from rows plus the protocol methods: `extHost.protocol.ts` when an ancestor of `Vine` provides it,
//!
//! ## Contract
//!
//! - Leaf `Proto_Source_At` of `Emit::Vine`; the parent router contract applies.

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use crate::RPC::Row::Struct as Row;

use crate::Vine::Shape::Collect::Fn as Collect;
use crate::Vine::Render::Fn as Render;
use crate::Vine::Source::Source_Methods::Fn as Source_Methods;

/// Renders `Water.proto` from rows plus the protocol methods:
/// `extHost.protocol.ts` when an ancestor of `Vine` provides it, else
/// `<WaterDir>/Protocol.json`.
pub fn Fn(
	Vine:&Path,

	Rows:&[Row],

	WaterDir:&Path,
) -> Result<String, String> {
	let Entries = Collect(Rows)?;

	let Source = Source_Methods(Vine, WaterDir)?;

	Ok(Render(&Entries, &Source))
}
