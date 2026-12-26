//! # Policy::Evidence::Test_Source::Relative: Editor-relative slash path
//!
//! ## Contract
//!
//! - `Fn(<Editor>, <Path>) -> String`: path relative to the Editor root with
//!   forward slashes.
//!
//! ## Limits
//!
//! - A path outside the Editor root is returned as its own slash-joined form.

/// Path relative to the Editor root with forward slashes.
pub fn Fn(Editor:&Path, Path:&Path) -> String {

	Path.strip_prefix(Editor)
		.unwrap_or(Path)
		.components()
		.map(|Component| Component.as_os_str().to_string_lossy().to_string())
		.collect::<Vec<_>>()
		.join("/")
}

use std::path::Path;
