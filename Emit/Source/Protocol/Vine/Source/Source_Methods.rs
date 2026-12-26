//! # Emit::Vine::Source::Source_Methods: Derives each shape's `$` methods from `extHost.protocol.ts` when present, else from `<WaterDir>/Protocol.json` `shapeMet
//!
//! ## Contract
//!
//! - Leaf `Source::Source_Methods` of `Emit::Vine`; the parent router contract
//!   applies.

/// Derives each shape's `$` methods from `extHost.protocol.ts` when present,
/// else from `<WaterDir>/Protocol.json` `shapeMethods`.
pub(crate) fn Fn(
	Vine:&Path,

	WaterDir:&Path,
) -> Result<BBTreeMap<String, Vec<String>>, String> {

	let Some(Path) = Protocol_Path(Vine) else {
		return crate::RPC::Protocol_Methods::Fn(WaterDir);
	};

	let Text = Hosted::File::Read::Fn(&Path)?;

	let Protocol =
		Schema::Schema::Inventory::Parse::Protocol::Fn(&Text, &Path)?;

	Ok(Protocol.Shape_Methods)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::{
	RPC::Row::Struct as Row,
	Vine::Source::Protocol_Path::Fn as Protocol_Path,
};
