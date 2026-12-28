//! # Emit::Cocoon::Protocol::Parse_JSON: Reads and parses one required JSON artifact at `Path`
//!
//! ## Contract
//!
//! - Leaf `Protocol::Parse_JSON` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// Reads and parses one required JSON artifact at `Path`.
pub(crate) fn Fn(Path:&Path, Prefix:&str) -> Result<Value, String> {

	let Some(Text) = Hosted::File::ReadOptional::Fn(Path) else {
		return Err(format!("{}_Missing: {}", Prefix, Path.display()));
	};

	Tabular::Record::JSON::Decode::Parse::Fn(&Text)
		.map_err(|Error| format!("{}_Invalid:{}", Prefix, Error))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
