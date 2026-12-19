//! # Policy::Digest: deterministic sha256 helpers
//!
//! ## Contract
//!
//! - `Hex(<Bytes>) -> String`: lowercase hex sha256 over bytes.
//! - `Text(<Text>) -> String`: lowercase hex sha256 over UTF-8 text.
//! - `Inputs(<Inputs>) -> String`: sha256 over one `path:digest` line per given
//!   input.
//! - `MUST` emit lowercase hex only.
//!
//! ## Limits
//!
//! - `Inputs` neither sorts nor deduplicates its argument; callers pass the
//!   pinned list sorted.

use sha2::Digest as _;

use crate::Model::Input_Digest;

/// Lowercase hex sha256 over bytes.
pub fn Hex(Bytes:&[u8]) -> String {
	let Hash = sha2::Sha256::digest(Bytes);

	let mut Out = String::with_capacity(Hash.len() * 2);

	for Byte in Hash.iter() {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Out
}

/// Lowercase hex sha256 over text.
pub fn Text(Text:&str) -> String { Hex(Text.as_bytes()) }

/// Digest over the given pinned inputs: one `path:digest` line each.
pub fn Inputs(Inputs:&[Input_Digest]) -> String {
	let mut Body = String::new();

	for Input in Inputs {
		Body.push_str(&Input.Path);

		Body.push(':');

		Body.push_str(&Input.Digest);

		Body.push('\n');
	}

	Text(&Body)
}
