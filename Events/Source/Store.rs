//! # Events::Store: the in-memory event ring
//!
//! ## What this is
//!
//! One process-wide `Mutex<Vec<Row>>` behind a `OnceLock`.
//!
//! ## What it refuses
//!
//! - Nothing: the mutex is the only synchronization; a poisoned lock returns
//!   an error at the call site.

use std::sync::{Mutex, OnceLock};

static Store:OnceLock<Mutex<Vec<crate::Row::Struct>>> = OnceLock::new();

/// Returns the process-wide event store.
pub fn Fn() -> &'static Mutex<Vec<crate::Row::Struct>> {
	Store.get_or_init(|| Mutex::new(Vec::new()))
}
