//! # Surface::Surface::Source::Land_Of: derive the Land root
//!
//! ## Contract
//!
//! - `Fn(Common, Mountain) -> Result<PathBuf, String>`: derives the Land root
//!   from the Common (or Mountain) element directory.
//!
//! ## Limits
//!
//! - Returns `Source_Missing` when neither path yields a parent pair.

/// The Land root, derived from the Common (or Mountain) element directory.
pub(crate) fn Fn(Common:&Path, Mountain:&Path) -> Result<PathBuf, String> {

	let Common = Hosted::File::Canonical::Fn(Common);

	let Mountain = Hosted::File::Canonical::Fn(Mountain);

	let FromCommon =
		Common.parent().and_then(Path::parent).map(Path::to_path_buf);

	FromCommon
		.or(Mountain.parent().and_then(Path::parent).map(Path::to_path_buf))
		.ok_or_else(|| "Source_Missing".to_string())
}

use std::path::{Path, PathBuf};
