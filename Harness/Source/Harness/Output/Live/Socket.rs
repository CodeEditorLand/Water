//! # Harness::Harness::Output::Live::Socket: Socket
//!
//! ## Contract
//!
//! - Leaf `Socket` of `Harness::Harness::Output::Live`; the parent router
//!   contract applies.

/// The socket path for one harness run (short deterministic path under the
/// temp dir so `sockaddr_un` stays below `SUN_LEN` on macOS).
pub fn Fn(WaterDir:&Path) -> PathBuf {

	let Text = WaterDir.to_string_lossy();

	let Hash = Hosted::Digest::Fnv64::Fn(Text.as_bytes());

	std::env::temp_dir().join(format!("water-ev-{Hash}.sock"))
}

use std::path::{Path, PathBuf};
