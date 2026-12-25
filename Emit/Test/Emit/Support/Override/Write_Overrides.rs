//! # Emit::Test::Support::Override::Write_Overrides: Writes `Override/Water/Overrides.rs` with the given text
//!
//! ## Contract
//!
//! - Leaf `Support::Override::Write_Overrides` of `Emit::Test`; the parent
//!   router contract applies.

/// Writes `Override/Water/Overrides.rs` with the given text.
pub(crate) fn Fn(WaterDir:&Path, Text:&str) {
	let Root = crate::Support::Override::Override_Root::Fn(WaterDir);

	std::fs::create_dir_all(&Root).expect("create override root");

	std::fs::write(Root.join("Overrides.rs"), Text).expect("write overrides");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
