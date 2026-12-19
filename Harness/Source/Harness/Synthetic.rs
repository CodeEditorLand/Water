//! # WaterHarness::Harness::Synthetic: optionally materialise the synthetic extension
//!
//! ## What this is
//!
//! When `WaterDir/schema.json` exists, builds the schema-driven `water-probe`
//! extension with `Extension::Build::Synthetic::Fn` into
//! `<ServerRoot>/extensions/water-probe` before the server starts, so the
//! server's extension scan loads it. When no schema is present the stage is a
//! no-op (`Ok(None)`).
//!
//! ## What it refuses
//!
//! - A schema without `dictionary.json`: `Dictionary_Missing`.
//! - A schema or extension build failure: `Synthetic_Build_Failed: <reason>`.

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
pub fn Prepare(
	WaterDir:&Path,

	ServerRoot:&Path,
) -> Result<Option<Prepared>, String> {
	let Schema = WaterDir.join("schema.json");

	if !Schema.is_file() {
		return Ok(None);
	}

	let Dictionary = WaterDir.join("dictionary.json");

	if !Dictionary.is_file() {
		return Err("Dictionary_Missing".into());
	}

	let Out = ServerRoot.join("extensions").join("water-probe");

	let Methods =
		Extension::Build::Synthetic::Fn(&Schema, &Dictionary, &Out)
			.map_err(|Error| format!("Synthetic_Build_Failed: {}", Error))?;

	Ok(Some(Prepared { Methods, Path:Out }))
}
