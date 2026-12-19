//! # WaterPolicy::Digest: deterministic sha256 helpers
//!
//! ## What this is
//!
//! One owner for digests: `Hex` renders a sha256 over bytes as lowercase hex,
//! `Text` hashes UTF-8 text, and `Inputs` hashes the sorted pinned input
//! list into one document digest.
//!
//! ## What it refuses
//!
//! - Nothing: hashing is infallible.

use sha2::Digest as _;

use crate::Model::Input_Digest;

/// Lowercase hex sha256 over bytes.
pub fn Hex(Bytes: &[u8]) -> String {
	let Hash = sha2::Sha256::digest(Bytes);

	let mut Out = String::with_capacity(Hash.len() * 2);

	for Byte in Hash.iter() {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Out
}

/// Lowercase hex sha256 over text.
pub fn Text(Text: &str) -> String { Hex(Text.as_bytes()) }

/// Digest over the sorted pinned inputs: one `path:digest` line each.
pub fn Inputs(Inputs: &[Input_Digest]) -> String {
	let mut Body = String::new();

	for Input in Inputs {
		Body.push_str(&Input.Path);
		Body.push(':');
		Body.push_str(&Input.Digest);
		Body.push('\n');
	}

	Text(&Body)
}
