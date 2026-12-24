//! # LibraryWater::Repository::Database::Cache: process-wide database cache
//!
//! ## Contract
//!
//! - `Const: OnceLock<Mutex<Option<(PathBuf, Arc<Database>)>>>`: one
//!   `(PathBuf, Arc<Database>)` entry cached per process and reused when
//!   `Root` matches.
//!
//! ## Limits
//!
//! - Caches only one root per process: opening a different root replaces the
//!   cached entry, while previously returned `Arc` handles stay valid.

/// Process-wide cache of the last opened root and shared database handle.
pub(super) static Const:OnceLock<Mutex<Option<(PathBuf, Arc<Database>)>>> =
	OnceLock::new();

use std::{
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
};

use redb::Database;
