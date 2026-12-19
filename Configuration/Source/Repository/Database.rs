//! # Repository::Database: the redb database of Water
//!
//! ## What this is
//!
//! Opens (or creates) `<Root>/Water.redb` once per process and returns the
//! shared `Arc<Database>`: the authoritative row store (tables in
//! `Repository::Table`), with the JSON files under `tiles/` and `receipts/`
//! kept as git-reviewable projections. Reusing one handle avoids reopening
//! (and re-locking) the database for every row write.
//!
//! ## What it refuses
//!
//! - A database that cannot be created or opened: returned as `Err`.

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex, OnceLock},
};

use redb::Database;

static Cache:OnceLock<Mutex<Option<(PathBuf, Arc<Database>)>>> =
	OnceLock::new();

/// Opens or creates the Water redb database, shared per process.
pub fn Fn(Root:&Path) -> Result<Arc<Database>, String> {
	let mut Guard = Cache
		.get_or_init(|| Mutex::new(None))
		.lock()
		.map_err(|_| "Database_Cache_Poisoned".to_string())?;

	if let Some((Cached, Db)) = Guard.as_ref() {
		if Cached == Root {
			return Ok(Arc::clone(Db));
		}
	}

	std::fs::create_dir_all(Root).map_err(|Error| Error.to_string())?;

	let Shared = Arc::new(
		Database::create(Root.join("Water.redb"))
			.map_err(|Error| Error.to_string())?,
	);

	*Guard = Some((Root.to_path_buf(), Arc::clone(&Shared)));

	Ok(Shared)
}
