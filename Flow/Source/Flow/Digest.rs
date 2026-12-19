//! # WaterFlow::Flow::Digest: fixpoint digest inputs
//!
//! ## What this is
//!
//! Declares the digest submodules: `Files` (input list), `Canonical` (bytes
//! projection), `File_Digests` (per-file diagnostics) and `Digest_Fn` (the
//! fixpoint digest).
//!
//! ## What it refuses
//!
//! - Nothing: a declaration file.

#[path = "Digest/Canonical.rs"]
pub mod Canonical;

#[path = "Digest/Digest_Fn.rs"]
pub mod Digest_Fn;

#[path = "Digest/File_Digests.rs"]
pub mod File_Digests;

#[path = "Digest/Files.rs"]
pub mod Files;
