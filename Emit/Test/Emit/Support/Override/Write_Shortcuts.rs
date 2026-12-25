//! # Emit::Test::Support::Override::Write_Shortcuts: Writes `<WaterDir>/Shortcuts.json` with the given text
//!
//! ## Contract
//!
//! - Leaf `Support::Override::Write_Shortcuts` of `Emit::Test`; the parent
//!   router contract applies.

/// Writes `<WaterDir>/Shortcuts.json` with the given text.
pub(crate) fn Fn(WaterDir:&Path, Text:&str) {
	std::fs::write(WaterDir.join("Shortcuts.json"), Text)
		.expect("write shortcuts");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
