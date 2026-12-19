//! # Water::Repository: the files + git repository
//!
//! ## What this is
//!
//! Water is the repository: tiles, layers, events, profiles, receipts,
//! decisions live as files (path = identity, canonical JSON sealed by sha256,
//! idempotent upserts). `Repository::Path` maps a row to a path,
//! `Repository::Write` writes it, `Repository::Read` reads it and
//! `Repository::Merge` owns the CRDT rule (none → write, same digest → no-op,
//! different digest → `Digest_Conflict`).
//!
//! ## What it refuses
//!
//! - Two different digests for one key: refused by `Repository::Merge`.

pub mod Database;

pub mod Merge;

pub mod Path;

pub mod Read;

pub mod Table;

pub mod Write;

/// The repository rooted at a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Root directory of the Water repository.
	pub Root:std::path::PathBuf,
}

impl Struct {
	/// Creates a repository handle at `Root`.
	pub fn New(Root:impl Into<std::path::PathBuf>) -> Struct {
		Struct { Root:Root.into() }
	}
}
