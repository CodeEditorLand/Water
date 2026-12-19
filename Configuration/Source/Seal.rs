//! # Water::Seal: sha256 digest helper
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> String`: returns the lowercase hex sha256 digest (64
//!   characters) of the UTF-8 bytes of `Text`.
//! - Refuses nothing: sha256 is total over byte slices (mechanism: pure
//!   function).
//!
//! ## Limits
//!
//! - Does not canonicalize input; the caller's string layout is the contract.
//! - Unkeyed and not constant-time; does not verify or compare digests.

use sha2::{Digest, Sha256};

/// Returns the lowercase hex sha256 digest of `Text`.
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
