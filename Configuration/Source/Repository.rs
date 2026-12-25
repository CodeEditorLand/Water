//! # LibraryWater::Repository: the files + git repository
//!
//! ## Contract
//!
//! - `Handle::Struct`: repository handle rooted at `Root`.
//! - `Handle::Struct::New(Root:impl Into<std::path::PathBuf>) ->
//!   Handle::Struct`: stores `Root` as a handle without touching the
//!   filesystem.
//! - Child modules: `Path` maps a row to a path, `Write` writes a tile row,
//!   `Read` reads a tile row, `Merge` owns the CRDT rule (none -> write, same
//!   digest -> no-op, different digest -> `Digest_Conflict`), `Database` opens
//!   the shared redb store, and `Table` defines its tables.
//! - Refuses nothing at this level: `New` is total (mechanism: type); children
//!   own their refusals.
//!
//! ## Limits
//!
//! - `New` does not create, validate, or lock `Root` and does not open the
//!   database; `Repository::Database::Fn` does that on first use.
//! - Does not provide cross-row transactions or rollback across the redb store
//!   and projection files.

/// Opens the shared redb database.
#[path = "Repository/Database.rs"]
pub mod Database;

/// The repository handle rooted at a directory.
#[path = "Repository/Handle.rs"]
pub mod Handle;

/// The CRDT write rule.
#[path = "Repository/Merge.rs"]
pub mod Merge;

/// Maps row keys to file paths.
#[path = "Repository/Path.rs"]
pub mod Path;

/// Reads a tile row.
#[path = "Repository/Read.rs"]
pub mod Read;

/// Redb table definitions.
#[path = "Repository/Table.rs"]
pub mod Table;

/// Writes a tile row to redb and its projection.
#[path = "Repository/Write.rs"]
pub mod Write;
