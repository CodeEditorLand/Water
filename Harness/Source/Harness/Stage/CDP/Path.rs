//! # Harness::Harness::Stage::CDP::Path: Path
//!
//! ## Contract
//!
//! - Leaf `Path` of `Harness::Harness::Stage::CDP`; the parent router contract applies.

use std::path::{Path, PathBuf};

/// Sidecar path under the harness output root.
pub fn Fn(WaterDir:&Path) -> PathBuf {
	WaterDir.join("Harness").join("CDP.json")
}
