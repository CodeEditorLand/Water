//! # Coverage::Coverage::Schema::Editor_Paths: Editor schema sources
//!
//! ## Contract
//!
//! - `Fn(Editor:&Path) -> Result<(PathBuf, PathBuf), String>`: resolves the two
//!   schema TypeScript sources under an Editor root (repo root with `src/`, or
//!   the `src/` directory itself).
//! - Refuses an Editor missing the two schema sources (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Checks file existence only; it does not validate the sources.

/// Resolves the two schema TypeScript sources under an Editor root (repo root
/// with `src/`, or the `src/` directory itself).
pub fn Fn(Editor:&Path) -> Result<(PathBuf, PathBuf), String> {

	let Features = Path::new("vs")
		.join("editor")
		.join("common")
		.join("services")
		.join("languageFeatures.ts");

	let ExtHost = Path::new("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.api.impl.ts");

	for Base in [Editor.join("src"), Editor.to_path_buf()] {
		let FeaturesPath = Base.join(&Features);

		let ExtHostPath = Base.join(&ExtHost);

		if FeaturesPath.is_file() && ExtHostPath.is_file() {
			return Ok((FeaturesPath, ExtHostPath));
		}
	}

	Err(format!(
		"schema sources not found under {} (expected \
		 src/vs/editor/common/services/languageFeatures.ts and \
		 src/vs/workbench/api/common/extHost.api.impl.ts)",
		Editor.display()
	))
}

use std::path::{Path, PathBuf};
