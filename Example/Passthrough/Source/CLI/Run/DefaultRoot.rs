//! # CLI::Run::DefaultRoot: default example root
//!
//! ## Contract
//!
//! - Leaf `DefaultRoot` of `CLI::Run`; the parent router contract applies.

use std::path::PathBuf;

/// The default root: `ExamplePassthrough` under the system temp directory.
pub(super) fn Fn() -> PathBuf {
	std::env::temp_dir().join("ExamplePassthrough")
}
