//! # Water::Seal: sha256 digest helper
//!
//! ## What this is
//!
//! One deterministic seal for rows: sha256 over a canonical string, hex
//! encoded. Every row (Tile, Layer, Seep, Profile, Receipt, Gap) carries one.
//!
//! ## What it refuses
//!
//! - Nothing: sha256 is total; the canonical string is the caller's contract.

use sha2::{Digest, Sha256};

/// Sha256 hex digest of `Text`.
pub fn Fn(Text:&str) -> String {
	let mut Hasher = Sha256::new();

	Hasher.update(Text.as_bytes());

	let Bytes = Hasher.finalize();

	let mut Out = String::with_capacity(64);

	for Byte in Bytes.iter() {
		Out.push_str(&format!("{:02x}", Byte));
	}

	Out
}
