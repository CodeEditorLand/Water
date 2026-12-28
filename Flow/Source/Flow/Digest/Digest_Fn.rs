//! # Flow::Flow::Digest::Digest_Fn: fixpoint digest
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<String, String>`: SHA-256 over each present
//!   `Files::Entries` file, feeding the name bytes, a `0u8` separator, the
//!   little-endian `u64` byte length and the `Canonical::Fn` bytes, returned as
//!   lower-case hex.
//! - `MUST` feed the same input in the same order every call, so equal files
//!   yield equal digests (mechanism: `Files::Entries` order).
//! - Refuses an unreadable input through `Canonical::Fn` (mechanism:
//!   `Result`/`?`).
//!
//! ## Limits
//!
//! - Skips absent files without notice; a directory without any input digests
//!   the empty byte stream.
//! - Covers no directory metadata, mtime or file list beyond `Files::Entries`.

/// Computes the fixpoint digest of `WaterDir`.
///
/// # Errors
///
/// Returns the `<path>: <error>` refusal of `Canonical::Fn`.
pub fn Fn(WaterDir:&Path) -> Result<String, String> {

	let mut Hasher = Hosted::Digest::Stream::Struct::New();

	for Name in Files::Entries {
		let Path = WaterDir.join(Name);

		if !Path.is_file() {
			continue;
		}

		let Bytes = Canonical::Fn(Name, &Path)?;

		Hasher.Update(Name.as_bytes());

		Hasher.Update(&[0u8]);

		Hasher.Update(&(Bytes.len() as u64).to_le_bytes());

		Hasher.Update(&Bytes);
	}

	Ok(Hasher.Finish())
}

use std::path::Path;

use super::{Canonical, Files};
