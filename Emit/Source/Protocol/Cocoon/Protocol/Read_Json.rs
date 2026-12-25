//! # Emit::Cocoon::Protocol::Read_Json: Reads and parses a required JSON artifact under `Prefix`; the R2P2 ledger falls back to `<WaterDir>/Target/RouteState.js
//!
//! ## Contract
//!
//! - Leaf `Protocol::Read_Json` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// Reads and parses a required JSON artifact under `Prefix`; the R2P2 ledger
/// falls back to `<WaterDir>/Target/RouteState.json`.
pub(crate) fn Fn(
	WaterDir:&Path,

	Relative:&str,

	Prefix:&str,
) -> Result<Value, String> {
	let Path = WaterDir.join(Relative);

	if Path.is_file() {
		return Parse_Json(&Path, Prefix);
	}

	if Relative == "RouteState.json" {
		let Target = WaterDir.join("Target").join(Relative);

		if Target.is_file() {
			return Parse_Json(&Target, Prefix);
		}
	}

	Err(format!("{}_Missing: {}", Prefix, Path.display()))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use serde_json::Value;

use crate::Cocoon::Protocol::Parse_Json::Fn as Parse_Json;
