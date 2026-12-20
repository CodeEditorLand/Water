//! # Flow::Flow::Digest::File_Digests: per-file digest diagnostics
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: returns a JSON object
//!   mapping each present `Files::Entries` name to the lower-case hex SHA-256
//!   of its `Canonical::Fn` bytes, so a non-converging input is visible in
//!   `Flow.json`.
//! - `MUST` use the same bytes as `Digest_Fn` (mechanism: `Canonical::Fn`).
//! - Refuses an unreadable input through `Canonical::Fn` (mechanism:
//!   `Result`/`?`).
//!
//! ## Limits
//!
//! - Omits absent files from the object.

use std::path::Path;

use serde_json::Value;

use super::{Canonical, Files, Hex};

/// Computes the per-file digests of `WaterDir`.
///
/// # Errors
///
/// Returns the `<path>: <error>` refusal of `Canonical::Fn`.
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

		Out.insert(Name.to_string(), Value::String(Hex::Fn(&Hash)));
	}

	Ok(Value::Object(Out))
}
