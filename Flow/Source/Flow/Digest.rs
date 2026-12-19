//! # Flow::Flow::Digest: fixpoint digest inputs
//!
//! ## Contract
//!
//! - Declares the digest submodules: `Files` (input list), `Canonical` (bytes
//!   projection), `File_Digests` (per-file diagnostics), `Digest_Fn` (the
//!   fixpoint digest) and `Hex` (lowercase hex encoding).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Files`, `Canonical`,
//!   `File_Digests` and `Digest_Fn` own the digest.

#[path = "Digest/Canonical.rs"]
pub mod Canonical;

#[path = "Digest/Digest_Fn.rs"]
pub mod Digest_Fn;

#[path = "Digest/File_Digests.rs"]
pub mod File_Digests;

#[path = "Digest/Hex.rs"]
pub mod Hex;

#[path = "Digest/Files.rs"]
pub mod Files;
