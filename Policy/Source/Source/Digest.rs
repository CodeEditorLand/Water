//! # Policy::Source::Digest: deterministic sha256 helpers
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

pub mod Inputs;

pub mod Text;

/// Lowercase hex sha256 over bytes.
pub fn Hex(Bytes:&[u8]) -> String {

	let Hash = sha2::Sha256::digest(Bytes);

	Hosted::Hex::Fn(&Hash)
}

use sha2::Digest as _;

use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
