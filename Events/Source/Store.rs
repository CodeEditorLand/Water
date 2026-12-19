//! # Events::Store: the in-memory event ring (bbtree)
//!
//! ## What this is
//!
//! A `BBTreeMap<u64, Row>` (ordered B+-tree, `bbtree::unsync`) behind a
//! `Mutex`, keyed by a monotonic sequence: the ring keeps the newest
//! `MaxEvents` rows, `Take` scans in key order and resets the map.
//!
//! ## What it refuses
//!
//! - Nothing: a poisoned lock returns an error at the call site.

use std::sync::{Mutex, OnceLock};

use bbtree::BBTreeMap;

/// The store state: ordered rows, next sequence, current count.
pub struct State {
	/// Rows keyed by sequence.
	pub Map:BBTreeMap<u64, crate::Row::Struct>,

	/// Next sequence number.
	pub Next:u64,

	/// Number of rows in `Map`.
	pub Count:usize,
}

static Store:OnceLock<Mutex<State>> = OnceLock::new();

/// Returns the process-wide event store.
pub fn Fn() -> &'static Mutex<State> {
	Store.get_or_init(|| {
		Mutex::new(State { Count:0, Map:BBTreeMap::new(), Next:0 })
	})
}
