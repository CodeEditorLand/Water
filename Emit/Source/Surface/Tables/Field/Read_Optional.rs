//! # Emit::Tables::Field::Read_Optional: Reads an optional JSON artifact, parsing errors under `Prefix`
//!
//! ## Contract
//!
//! - Leaf `Field::Read_Optional` of `Emit::Tables`; the parent router contract
//!   applies.

/// Reads an optional JSON artifact, parsing errors under `Prefix`.
pub(crate) fn Fn(
	WaterDir:&Path,

	Name:&str,

	Prefix:&str,
) -> Result<Option<Value>, String> {

	let Path = WaterDir.join(Name);

	let Some(Text) = Hosted::File::ReadOptional::Fn(&Path) else {
		return Ok(None);
	};

	Ok(Some(
		Hosted::JSON::Parse::Fn(&Text)
			.map_err(|Error| format!("{}:{}", Prefix, Error))?,
	))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
