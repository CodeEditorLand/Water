//! # Emit::Test::Support::Override::Write_Protocol: Writes `<WaterDir>/Protocol.json` with the given text
//!
//! ## Contract
//!
//! - Leaf `Support::Override::Write_Protocol` of `Emit::Test`; the parent
//!   router contract applies.

/// Writes `<WaterDir>/Protocol.json` with the given text.
pub(crate) fn Fn(WaterDir:&Path, Text:&str) {
	std::fs::write(WaterDir.join("Protocol.json"), Text)
		.expect("write protocol");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
