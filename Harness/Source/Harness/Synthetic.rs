//! # Harness::Harness::Synthetic: optionally materialise the synthetic extension
//!
//! ## Contract
//!
//! - `Prepare(WaterDir, ServerRoot) -> Result<Option<Prepared>, String>`: when
//!   `<WaterDir>/Schema.json` is a file, builds the schema-driven `water-probe`
//!   extension with `Extension::Build::Synthetic::Fn` into
//!   `<ServerRoot>/extensions/water-probe` so the extension scan of Rest's
//!   compiled server build loads it; returns `Ok(None)` when no schema exists.
//! - `MUST NOT` write under `ServerRoot` when `<WaterDir>/Schema.json` is
//!   absent.
//! - Refuses a schema without `<WaterDir>/Dictionary.json`
//!   (`Dictionary_Missing`) and a failing extension build
//!   (`Synthetic_Build_Failed: <reason>`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not verify that the server later loads or activates the built
//!   extension.

use std::path::{Path, PathBuf};

/// What the synthetic stage materialised.
#[derive(Debug, Clone)]
pub struct Prepared {
	/// Directory written under the server's `extensions/` tree.
	pub Path:PathBuf,

	/// Number of schema-derived `languages.register*Provider` call sites.
	pub Methods:usize,
}

/// Builds the synthetic extension into the server tree when a schema exists.
///
/// # Errors
///
/// Returns `Dictionary_Missing` when `Schema.json` exists without
/// `Dictionary.json`, and `Synthetic_Build_Failed: <reason>` when
/// `Extension::Build::Synthetic::Fn` fails.
pub fn Prepare(
	WaterDir:&Path,

	ServerRoot:&Path,
) -> Result<Option<Prepared>, String> {
	let Schema = WaterDir.join("Schema.json");

	if !Schema.is_file() {
		return Ok(None);
	}

	let Dictionary = WaterDir.join("Dictionary.json");

	if !Dictionary.is_file() {
		return Err("Dictionary_Missing".into());
	}

	let Out = ServerRoot.join("extensions").join("water-probe");

	let Methods =
		Extension::Build::Synthetic::Fn(&Schema, &Dictionary, &Out)
			.map_err(|Error| format!("Synthetic_Build_Failed: {}", Error))?;

	Ok(Some(Prepared { Methods, Path:Out }))
}
