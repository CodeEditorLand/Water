//! # Events::Store: the in-memory event ring (bbtree)
//!
//! ## Contract
//!
//! - `State` holds the ordered `Map` (`BBTreeMap<u64, Row::Struct>` keyed by
//!   monotonic sequence), the next sequence `Next` and the current `Count`.
//! - `Fn() -> &'static Mutex<State>`: returns the process-wide store,
//!   initialised empty on first use.
//! - `MUST` be the only store: one `OnceLock` per process (mechanism:
//!   `OnceLock`).
//! - Refuses nothing: locking is the caller's job, so `Push` and `Take` map a
//!   poisoned mutex to `Store_Poisoned` (mechanism: `Result` at the call site).
//!
//! ## Limits
//!
//! - Holds no persistence and no eviction: `Push` owns the `MaxEvents` bound
//!   and `Take` empties the map.
//! - Rows live only in this process; nothing is shared across processes.
//! - `Count` is maintained by the callers, not derived from `Map`.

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

/// The process-wide store, initialised on first access.
static Store:OnceLock<Mutex<State>> = OnceLock::new();

/// Returns the process-wide event store.
pub fn Fn() -> &'static Mutex<State> {

	Store.get_or_init(|| {
		Mutex::new(State { Count:0, Map:BBTreeMap::new(), Next:0 })
	})
}
