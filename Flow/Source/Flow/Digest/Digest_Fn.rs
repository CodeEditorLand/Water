//! # WaterFlow::Flow::Digest::Digest_Fn: fixpoint digest
//!
//! ## What this is
//!
//! Deterministic SHA-256 over the present digest inputs of `WaterDir`, using
//! `Canonical::Fn` bytes.
//!
//! ## What it refuses
//!
//! - Unreadable input: `Err` naming the file and error.

use std::path::Path;

use super::Canonical;
use super::Files;

pub fn Fn(WaterDir:&Path) -> Result<String, String> {
	use sha2::Digest as _;

	let mut Hasher = sha2::Sha256::new();

	for Name in Files::Entries {
		let Path = WaterDir.join(Name);

		if !Path.is_file() {
			continue;
		}

		let Bytes = Canonical::Fn(Name, &Path)?;

		Hasher.update(Name.as_bytes());

		Hasher.update([0u8]);

		Hasher.update((Bytes.len() as u64).to_le_bytes());

		Hasher.update(&Bytes);
	}

	let Hash = Hasher.finalize();

	let mut Out = String::with_capacity(Hash.len() * 2);

	for Byte in Hash.iter() {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Ok(Out)
}
