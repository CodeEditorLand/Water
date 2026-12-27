//! # Flow::Flow::Digest::Hex: lowercase hex encoding
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: encodes bytes as lowercase hexadecimal, two
//!   characters per byte.
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - Encoding only: callers hash with `Hosted::Digest` (or `super::Digest_Fn`)
//!   and pass the digest bytes here.

/// Lower-case hex encoding of bytes.
pub fn Fn(Bytes:&[u8]) -> String { Hosted::Hex::Fn(Bytes) }
