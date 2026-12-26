//! # Environment::Environment::Support::Simplify: strip Windows verbatim prefixes
//!
//! ## Contract
//!
//! - `Fn(Path:PathBuf) -> PathBuf`: removes a Windows verbatim `\\?\` prefix so
//!   the generated `tsconfig.json` and `Manifest.json` carry plain absolute
//!   paths that TypeScript and pnpm accept. On other hosts the path is
//!   unchanged.
//!
//! ## Limits
//!
//! - Handles the `\\?\` and `\\?\UNC\` prefixes only.

/// Removes a Windows verbatim `\\?\` prefix so the generated `tsconfig.json`
/// and `Manifest.json` carry plain absolute paths that TypeScript and pnpm
/// accept. On other hosts the path is unchanged.
pub(in super::super) fn Fn(Path:PathBuf) -> PathBuf {

	#[cfg(windows)]
	{
		let Text = Path.to_string_lossy();

		if let Some(Rest) = Text.strip_prefix(r"\\?\UNC\") {
			return PathBuf::from(format!(r"\\{}", Rest));
		}

		if let Some(Rest) = Text.strip_prefix(r"\\?\") {
			return PathBuf::from(Rest.to_string());
		}
	}

	Path
}

use std::path::PathBuf;
