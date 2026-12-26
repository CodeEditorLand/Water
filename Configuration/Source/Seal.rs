//! # LibraryWater::Seal: sha256 digest helper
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

/// Returns the lowercase hex sha256 digest of `Text`.
pub fn Fn(Text:&str) -> String {

	let Bytes = sha2::Sha256::digest(Text.as_bytes());

	Hosted::Hex::Fn(&Bytes)
}

use sha2::Digest as _;
