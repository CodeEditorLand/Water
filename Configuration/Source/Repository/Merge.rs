//! # LibraryWater::Repository::Merge: the CRDT write rule
//!
//! ## Contract
//!
//! - `Fn(Current:Option<&str>, Next:&str) -> Result<bool, String>`: seals
//!   `Current` and `Next` with sha256; returns `Ok(true)` when there is no
//!   current value, `Ok(false)` when both digests match, and refuses with
//!   `Digest_Conflict` when they differ.
//! - `MUST NOT` apply last-writer-wins on differing content (mechanism: `Err`
//!   on the differing-digest branch).
//!
//! ## Limits
//!
//! - Compares full-string sha256 digests only; does not canonicalize JSON or
//!   perform field-level merges.
//! - Any content difference is a conflict, even when only formatting differs if
//!   the sealed strings differ.
//! - Does not read or write storage; the caller applies the boolean.

/// Returns whether `Next` must be written, or refuses on conflict.
///
/// # Errors
///
/// Returns `Digest_Conflict` when `Current` exists with a different sha256
/// digest than `Next`.
pub fn Fn(Current:Option<&str>, Next:&str) -> Result<bool, String> {

	let NextDigest = crate::Seal::Fn(Next);

	let Some(Existing) = Current else {
		return Ok(true);
	};

	if crate::Seal::Fn(Existing) == NextDigest {
		return Ok(false);
	}

	Err("Digest_Conflict".into())
}
