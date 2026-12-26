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

	let mut Hash:u64 = 0xCBF29CE484222325;

	for Byte in Text.as_bytes() {
		Hash ^= *Byte as u64;

		Hash = Hash.wrapping_mul(0x100000001B3);
	}

	std::env::temp_dir().join(format!("water-ev-{:016x}.sock", Hash))
}

use std::path::{Path, PathBuf};
