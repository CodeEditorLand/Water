//! # LibraryWater::Repository::Database: the redb database of Water
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result<Arc<Database>, String>`: ensures `Root` exists,
//!   opens or creates `<Root>/Water.redb` with `redb::Database::create`, and
//!   returns a shared `Arc<Database>`; one `(PathBuf, Arc<Database>)` entry is
//!   cached per process and reused when `Root` matches.
//! - `MUST NOT` reopen the database for a repeated call with the same `Root`
//!   (mechanism: `Cache` check under the mutex).
//! - Refuses a poisoned cache mutex with `Database_Cache_Poisoned` (mechanism:
//!   `Result` from `lock`).
//! - Refuses a directory or database creation failure with the underlying error
//!   string (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Caches only one root per process: opening a different root replaces the
//!   cached entry, while previously returned `Arc` handles stay valid.
//! - Does not create tables, validate schema, or close the database explicitly;
//!   receipts are not stored in this database by the crate.

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex, OnceLock},
};

use redb::Database;

/// Process-wide cache of the last opened root and shared database handle.
static Cache:OnceLock<Mutex<Option<(PathBuf, Arc<Database>)>>> =
	OnceLock::new();

/// Opens or creates `<Root>/Water.redb`, reusing the cached handle for `Root`.
///
/// # Errors
///
/// Returns `Database_Cache_Poisoned` if the cache mutex is poisoned, or the
/// underlying error string if `Root` cannot be created or the database cannot
/// be opened.
pub fn Fn(Root:&Path) -> Result<Arc<Database>, String> {

	let mut Guard = Cache
		.get_or_init(|| Mutex::new(None))
		.lock()
		.map_err(|_| "Database_Cache_Poisoned".to_string())?;

	if let Some((Cached, DB)) = Guard.as_ref() {
		if Cached == Root {
			return Ok(Arc::clone(DB));
		}
	}

	Hosted::File::Ensure::Fn(Root)?;

	let Shared = Arc::new(
		Database::create(Root.join("Water.redb"))
			.map_err(|Error| Error.to_string())?,
	);

	*Guard = Some((Root.to_path_buf(), Arc::clone(&Shared)));

	Ok(Shared)
}
