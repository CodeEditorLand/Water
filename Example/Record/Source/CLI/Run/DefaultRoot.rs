//! # CLI::Run::DefaultRoot: default example root
//!
//! ## Contract
//!
//! - Leaf `DefaultRoot` of `CLI::Run`; the parent router contract applies.

/// The default root: `ExampleRecord` under the system temp directory.
pub(super) fn Fn() -> PathBuf { std::env::temp_dir().join("ExampleRecord") }

use std::path::PathBuf;
