//! # Repository::Merge: the CRDT write rule
//!
//! ## What this is
//!
//! The merge rule for one key: no current value → write (`true`); same digest
//! → no-op (`false`); two different digests → `Digest_Conflict`. No silent
//! last-writer-wins.
//!
//! ## What it refuses
//!
//! - `Digest_Conflict` when the current and next values differ.

/// Returns whether `Next` must be written, or refuses on conflict.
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
