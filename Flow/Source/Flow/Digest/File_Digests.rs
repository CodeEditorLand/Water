//! # WaterFlow::Flow::Digest::File_Digests: per-file digest diagnostics
//!
//! ## What this is
//!
//! Per-file SHA-256 of each present digest input, recorded in `flow.json`
//! passes so a non-converging input is visible.
//!
//! ## What it refuses
//!
//! - Unreadable input: `Err` naming the file and error.

use std::path::Path;

use serde_json::Value;

use super::Canonical;
use super::Files;

pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	use sha2::Digest as _;

	let mut Out = serde_json::Map::new();

	for Name in Files::Entries {
		let Path = WaterDir.join(Name);

		if !Path.is_file() {
			continue;
		}

		let Bytes = Canonical::Fn(Name, &Path)?;

		let Hash = sha2::Sha256::digest(&Bytes);

		let mut Text = String::with_capacity(Hash.len() * 2);

		for Byte in Hash.iter() {
			Text.push_str(&format!("{Byte:02x}"));
		}

		Out.insert(Name.to_string(), Value::String(Text));
	}

	Ok(Value::Object(Out))
}
