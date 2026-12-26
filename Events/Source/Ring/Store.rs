//! # Events::Ring::Store: the in-memory event ring (bbtree)
//!
//! ## Contract
//!
//! - `State::Struct` holds the ordered `Map` (`BBTreeMap<u64, Row::Struct>`
//!   keyed by monotonic sequence), the next sequence `Next` and the current
//!   `Count`.
//! - `Fn() -> &'static Mutex<State::Struct>`: returns the process-wide store,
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

mod Instance;

pub mod State;

/// Returns the process-wide event store.
pub fn Fn() -> &'static Mutex<State::Struct> {

	Instance::Const.get_or_init(|| {
		Mutex::new(State::Struct { Count:0, Map:BBTreeMap::new(), Next:0 })
	})
}

use std::sync::Mutex;

use bbtree::unsync::BBTreeMap;
